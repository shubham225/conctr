#[cfg(not(feature = "server"))]
use conctr_app_dioxus::App;

fn main() -> Result<(), String> {
    #[cfg(feature = "server")]
    {
        let config = conctr_config::load_server().map_err(|err| err.to_string())?;
        let _logging_guard =
            conctr_observability::init(&config.logging).map_err(|err| err.to_string())?;
        conctr_app_dioxus::serve_workspace(&config.workspace)
    }
    #[cfg(not(feature = "server"))]
    {
        #[cfg(not(target_arch = "wasm32"))]
        let _logging_guard = {
            let logging = conctr_config::load_logging().map_err(|err| err.to_string())?;
            conctr_observability::init(&logging).map_err(|err| err.to_string())?
        };
        #[cfg(target_arch = "wasm32")]
        dioxus::logger::initialize_default();

        #[cfg(all(feature = "mobile", not(feature = "server")))]
        conctr_app_dioxus::configure_native_api()?;

        dioxus::launch(App);
        Ok(())
    }
}
