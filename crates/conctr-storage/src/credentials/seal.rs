use conctr_core::{CredentialId, CredentialMaterial};
use ring::{
    aead,
    rand::{SecureRandom, SystemRandom},
};
use std::{
    fs::File,
    io::{self, Read, Write},
    path::Path,
};
use zeroize::Zeroizing;

pub(super) struct Seal(aead::LessSafeKey);

impl Seal {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if file.metadata()?.permissions().mode() & 0o077 != 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Credential key must be private",
                ));
            }
        }
        let mut secret = Zeroizing::new(Vec::new());
        file.take(33).read_to_end(&mut secret)?;
        aead::UnboundKey::new(&aead::CHACHA20_POLY1305, &secret)
            .map(aead::LessSafeKey::new)
            .map(Self)
            .map_err(|_| io::Error::other("Invalid credential encryption key"))
    }

    pub(super) fn create(path: &Path) -> io::Result<Self> {
        let mut secret = Zeroizing::new([0; 32]);
        SystemRandom::new()
            .fill(&mut *secret)
            .map_err(|_| unavailable())?;
        let directory = path.parent().ok_or_else(unavailable)?;
        let mut file = tempfile::NamedTempFile::new_in(directory)?;
        file.write_all(&*secret)?;
        file.as_file().sync_all()?;
        match file.persist_noclobber(path) {
            Ok(_) => {}
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.error),
        }
        Self::open(path)
    }

    pub(super) fn encrypt(
        &self,
        id: CredentialId,
        material: &CredentialMaterial,
    ) -> io::Result<Vec<u8>> {
        let mut nonce = [0; aead::NONCE_LEN];
        SystemRandom::new()
            .fill(&mut nonce)
            .map_err(|_| unavailable())?;
        let mut payload = Zeroizing::new(serde_json::to_vec(material).map_err(|_| unavailable())?);
        self.0
            .seal_in_place_append_tag(
                aead::Nonce::assume_unique_for_key(nonce),
                aad(id),
                &mut *payload,
            )
            .map_err(|_| unavailable())?;
        let mut sealed = Vec::with_capacity(1 + nonce.len() + payload.len());
        sealed.push(1);
        sealed.extend_from_slice(&nonce);
        sealed.extend_from_slice(&payload);
        Ok(sealed)
    }

    pub(super) fn decrypt(
        &self,
        id: CredentialId,
        sealed: Vec<u8>,
    ) -> io::Result<CredentialMaterial> {
        let mut sealed = Zeroizing::new(sealed);
        let Some((version, rest)) = sealed.split_first_mut() else {
            return Err(unavailable());
        };
        if *version != 1 {
            return Err(unavailable());
        }
        let (nonce, payload) = rest
            .split_at_mut_checked(aead::NONCE_LEN)
            .ok_or_else(unavailable)?;
        let nonce = aead::Nonce::try_assume_unique_for_key(nonce).map_err(|_| unavailable())?;
        let plaintext = self
            .0
            .open_in_place(nonce, aad(id), payload)
            .map_err(|_| unavailable())?;
        serde_json::from_slice(plaintext).map_err(|_| unavailable())
    }
}

fn aad(id: CredentialId) -> aead::Aad<[u8; 16]> {
    aead::Aad::from(*uuid::Uuid::from(id).as_bytes())
}

fn unavailable() -> io::Error {
    io::Error::other("Cannot access encrypted credential material")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_survives_reopening_and_cannot_move_between_entries() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("credentials.key");
        let id = uuid::Uuid::now_v7().into();
        let other = uuid::Uuid::now_v7().into();
        let material = CredentialMaterial::Bearer {
            token: String::from("test-token-value").into(),
        };
        let (first, second) = {
            let seal = Seal::create(&path).unwrap();
            (
                seal.encrypt(id, &material).unwrap(),
                seal.encrypt(id, &material).unwrap(),
            )
        };
        assert_ne!(first, second);
        assert!(
            !first
                .windows(b"test-token-value".len())
                .any(|bytes| bytes == b"test-token-value")
        );

        let reopened = Seal::open(&path).unwrap();
        assert!(reopened.decrypt(other, second).is_err());
        let CredentialMaterial::Bearer { token } = reopened.decrypt(id, first).unwrap() else {
            panic!("unexpected authentication method");
        };
        assert_eq!(token.expose(), "test-token-value");
    }
}
