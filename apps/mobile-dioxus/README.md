# Conctr mobile launcher

Mobile is an existing workspace target scheduled for future removal. Current
product development targets web and desktop. The [mobile entry point](src/main.rs)
configures the native API client and launches the same
[product app](../../crates/conctr-app-dioxus/README.md).

## Run for Android maintenance

For maintenance on an Android development machine with its SDK configured, run
from the repository root.

```sh
dx serve --package conctr-mobile-dioxus --platform android
```

Packaged clients use the HTTPS API origin described in the
[native client settings](../../crates/conctr-api-dioxus/README.md).

For native logging settings, see the
[configuration and logging guide](../../docs/development/configuration.md).

## Contributing

See the [contributing guide](../../CONTRIBUTING.md) for the workspace workflow.
