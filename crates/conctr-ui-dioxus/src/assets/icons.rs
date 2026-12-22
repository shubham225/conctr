//! Protocol, authentication and integration artwork on Conctr’s icon grid.
//! Unqualified constants and groups use the monochrome edition.

macro_rules! icon_catalog {
    ($( $collection:ident { $( $family:literal => { $( $id:ident, $label:literal, $color:literal, $mono:literal, $dark:literal, $small:literal, $small_dark:literal; )+ } )+ } )+) => {
        pub mod color {
            use dioxus::prelude::*;
            $($($( #[doc = $label] pub const $id: Asset = asset!($color); )+)+)+
            $( pub const $collection: &[(&str, &[(&str, Asset)])] = &[$( ($family, &[$(($label, $id)),+]), )+]; )+
        }
        pub mod mono {
            use dioxus::prelude::*;
            $($($( #[doc = $label] pub const $id: Asset = asset!($mono); )+)+)+
            $( pub const $collection: &[(&str, &[(&str, Asset)])] = &[$( ($family, &[$(($label, $id)),+]), )+]; )+
        }
        pub mod color_on_dark {
            use dioxus::prelude::*;
            $($($( #[doc = $label] pub const $id: Asset = asset!($dark); )+)+)+
            $( pub const $collection: &[(&str, &[(&str, Asset)])] = &[$( ($family, &[$(($label, $id)),+]), )+]; )+
        }
        pub mod small {
            use dioxus::prelude::*;
            $($($( #[doc = $label] pub const $id: Asset = asset!($small); )+)+)+
            $( pub const $collection: &[(&str, &[(&str, Asset)])] = &[$( ($family, &[$(($label, $id)),+]), )+]; )+
        }
        pub mod small_on_dark {
            use dioxus::prelude::*;
            $($($( #[doc = $label] pub const $id: Asset = asset!($small_dark); )+)+)+
            $( pub const $collection: &[(&str, &[(&str, Asset)])] = &[$( ($family, &[$(($label, $id)),+]), )+]; )+
        }
    };
}

pub use mono::*;

icon_catalog! {
    BRAND_GROUPS {
        "Protocols" => {
            REST, "REST / HTTP",
                "/assets/icons/color/protocols/rest.svg",
                "/assets/icons/mono/protocols/rest.svg",
                "/assets/icons/color-on-dark/protocols/rest.svg",
                "/assets/icons/small/protocols/rest.svg",
                "/assets/icons/small-on-dark/protocols/rest.svg";
            SOAP, "SOAP / XML",
                "/assets/icons/color/protocols/soap.svg",
                "/assets/icons/mono/protocols/soap.svg",
                "/assets/icons/color-on-dark/protocols/soap.svg",
                "/assets/icons/small/protocols/soap.svg",
                "/assets/icons/small-on-dark/protocols/soap.svg";
            ODATA, "OData",
                "/assets/icons/color/protocols/odata.svg",
                "/assets/icons/mono/protocols/odata.svg",
                "/assets/icons/color-on-dark/protocols/odata.svg",
                "/assets/icons/small/protocols/odata.svg",
                "/assets/icons/small-on-dark/protocols/odata.svg";
            GRAPHQL, "GraphQL",
                "/assets/icons/color/protocols/graphql.svg",
                "/assets/icons/mono/protocols/graphql.svg",
                "/assets/icons/color-on-dark/protocols/graphql.svg",
                "/assets/icons/small/protocols/graphql.svg",
                "/assets/icons/small-on-dark/protocols/graphql.svg";
            GRPC, "gRPC",
                "/assets/icons/color/protocols/grpc.svg",
                "/assets/icons/mono/protocols/grpc.svg",
                "/assets/icons/color-on-dark/protocols/grpc.svg",
                "/assets/icons/small/protocols/grpc.svg",
                "/assets/icons/small-on-dark/protocols/grpc.svg";
            WEBHOOK, "Webhook / events",
                "/assets/icons/color/protocols/webhook.svg",
                "/assets/icons/mono/protocols/webhook.svg",
                "/assets/icons/color-on-dark/protocols/webhook.svg",
                "/assets/icons/small/protocols/webhook.svg",
                "/assets/icons/small-on-dark/protocols/webhook.svg";
            WEBSOCKET, "WebSocket",
                "/assets/icons/color/protocols/websocket.svg",
                "/assets/icons/mono/protocols/websocket.svg",
                "/assets/icons/color-on-dark/protocols/websocket.svg",
                "/assets/icons/small/protocols/websocket.svg",
                "/assets/icons/small-on-dark/protocols/websocket.svg";
            MQTT, "MQTT",
                "/assets/icons/color/protocols/mqtt.svg",
                "/assets/icons/mono/protocols/mqtt.svg",
                "/assets/icons/color-on-dark/protocols/mqtt.svg",
                "/assets/icons/small/protocols/mqtt.svg",
                "/assets/icons/small-on-dark/protocols/mqtt.svg";
            AMQP, "AMQP",
                "/assets/icons/color/protocols/amqp.svg",
                "/assets/icons/mono/protocols/amqp.svg",
                "/assets/icons/color-on-dark/protocols/amqp.svg",
                "/assets/icons/small/protocols/amqp.svg",
                "/assets/icons/small-on-dark/protocols/amqp.svg";
            SFTP, "SFTP",
                "/assets/icons/color/protocols/sftp.svg",
                "/assets/icons/mono/protocols/sftp.svg",
                "/assets/icons/color-on-dark/protocols/sftp.svg",
                "/assets/icons/small/protocols/sftp.svg",
                "/assets/icons/small-on-dark/protocols/sftp.svg";
            SMTP, "Email / SMTP",
                "/assets/icons/color/protocols/smtp.svg",
                "/assets/icons/mono/protocols/smtp.svg",
                "/assets/icons/color-on-dark/protocols/smtp.svg",
                "/assets/icons/small/protocols/smtp.svg",
                "/assets/icons/small-on-dark/protocols/smtp.svg";
            JDBC, "Database / JDBC",
                "/assets/icons/color/protocols/jdbc.svg",
                "/assets/icons/mono/protocols/jdbc.svg",
                "/assets/icons/color-on-dark/protocols/jdbc.svg",
                "/assets/icons/small/protocols/jdbc.svg",
                "/assets/icons/small-on-dark/protocols/jdbc.svg";
            ASYNCAPI, "AsyncAPI",
                "/assets/icons/color/protocols/asyncapi.svg",
                "/assets/icons/mono/protocols/asyncapi.svg",
                "/assets/icons/color-on-dark/protocols/asyncapi.svg",
                "/assets/icons/small/protocols/asyncapi.svg",
                "/assets/icons/small-on-dark/protocols/asyncapi.svg";
        }
        "Authentication" => {
            OAUTH2, "OAuth 2.0",
                "/assets/icons/color/authentication/oauth2.svg",
                "/assets/icons/mono/authentication/oauth2.svg",
                "/assets/icons/color-on-dark/authentication/oauth2.svg",
                "/assets/icons/small/authentication/oauth2.svg",
                "/assets/icons/small-on-dark/authentication/oauth2.svg";
            APIKEY, "API key",
                "/assets/icons/color/authentication/apikey.svg",
                "/assets/icons/mono/authentication/apikey.svg",
                "/assets/icons/color-on-dark/authentication/apikey.svg",
                "/assets/icons/small/authentication/apikey.svg",
                "/assets/icons/small-on-dark/authentication/apikey.svg";
            BASIC, "Basic auth",
                "/assets/icons/color/authentication/basic.svg",
                "/assets/icons/mono/authentication/basic.svg",
                "/assets/icons/color-on-dark/authentication/basic.svg",
                "/assets/icons/small/authentication/basic.svg",
                "/assets/icons/small-on-dark/authentication/basic.svg";
            JWT, "JWT / bearer",
                "/assets/icons/color/authentication/jwt.svg",
                "/assets/icons/mono/authentication/jwt.svg",
                "/assets/icons/color-on-dark/authentication/jwt.svg",
                "/assets/icons/small/authentication/jwt.svg",
                "/assets/icons/small-on-dark/authentication/jwt.svg";
            MTLS, "mTLS",
                "/assets/icons/color/authentication/mtls.svg",
                "/assets/icons/mono/authentication/mtls.svg",
                "/assets/icons/color-on-dark/authentication/mtls.svg",
                "/assets/icons/small/authentication/mtls.svg",
                "/assets/icons/small-on-dark/authentication/mtls.svg";
            SAML, "SAML / SSO",
                "/assets/icons/color/authentication/saml.svg",
                "/assets/icons/mono/authentication/saml.svg",
                "/assets/icons/color-on-dark/authentication/saml.svg",
                "/assets/icons/small/authentication/saml.svg",
                "/assets/icons/small-on-dark/authentication/saml.svg";
            NO_AUTH, "No auth",
                "/assets/icons/color/authentication/no-auth.svg",
                "/assets/icons/mono/authentication/no-auth.svg",
                "/assets/icons/color-on-dark/authentication/no-auth.svg",
                "/assets/icons/small/authentication/no-auth.svg",
                "/assets/icons/small-on-dark/authentication/no-auth.svg";
            HMAC, "HMAC signature",
                "/assets/icons/color/authentication/hmac.svg",
                "/assets/icons/mono/authentication/hmac.svg",
                "/assets/icons/color-on-dark/authentication/hmac.svg",
                "/assets/icons/small/authentication/hmac.svg",
                "/assets/icons/small-on-dark/authentication/hmac.svg";
            CERTIFICATE, "Certificate",
                "/assets/icons/color/authentication/certificate.svg",
                "/assets/icons/mono/authentication/certificate.svg",
                "/assets/icons/color-on-dark/authentication/certificate.svg",
                "/assets/icons/small/authentication/certificate.svg",
                "/assets/icons/small-on-dark/authentication/certificate.svg";
            SECRETS_VAULT, "Secrets vault",
                "/assets/icons/color/authentication/secrets-vault.svg",
                "/assets/icons/mono/authentication/secrets-vault.svg",
                "/assets/icons/color-on-dark/authentication/secrets-vault.svg",
                "/assets/icons/small/authentication/secrets-vault.svg",
                "/assets/icons/small-on-dark/authentication/secrets-vault.svg";
        }
        "Platform" => {
            FLOW, "Integration flow",
                "/assets/icons/color/platform/flow.svg",
                "/assets/icons/mono/platform/flow.svg",
                "/assets/icons/color-on-dark/platform/flow.svg",
                "/assets/icons/small/platform/flow.svg",
                "/assets/icons/small-on-dark/platform/flow.svg";
            CONNECTION, "Connection",
                "/assets/icons/color/platform/connection.svg",
                "/assets/icons/mono/platform/connection.svg",
                "/assets/icons/color-on-dark/platform/connection.svg",
                "/assets/icons/small/platform/connection.svg",
                "/assets/icons/small-on-dark/platform/connection.svg";
            DEPLOY, "Deploy",
                "/assets/icons/color/platform/deploy.svg",
                "/assets/icons/mono/platform/deploy.svg",
                "/assets/icons/color-on-dark/platform/deploy.svg",
                "/assets/icons/small/platform/deploy.svg",
                "/assets/icons/small-on-dark/platform/deploy.svg";
            MONITORING, "Monitoring",
                "/assets/icons/color/platform/monitoring.svg",
                "/assets/icons/mono/platform/monitoring.svg",
                "/assets/icons/color-on-dark/platform/monitoring.svg",
                "/assets/icons/small/platform/monitoring.svg",
                "/assets/icons/small-on-dark/platform/monitoring.svg";
            LOGS, "Logs",
                "/assets/icons/color/platform/logs.svg",
                "/assets/icons/mono/platform/logs.svg",
                "/assets/icons/color-on-dark/platform/logs.svg",
                "/assets/icons/small/platform/logs.svg",
                "/assets/icons/small-on-dark/platform/logs.svg";
            ALERT, "Alert",
                "/assets/icons/color/platform/alert.svg",
                "/assets/icons/mono/platform/alert.svg",
                "/assets/icons/color-on-dark/platform/alert.svg",
                "/assets/icons/small/platform/alert.svg",
                "/assets/icons/small-on-dark/platform/alert.svg";
            RETRY, "Retry",
                "/assets/icons/color/platform/retry.svg",
                "/assets/icons/mono/platform/retry.svg",
                "/assets/icons/color-on-dark/platform/retry.svg",
                "/assets/icons/small/platform/retry.svg",
                "/assets/icons/small-on-dark/platform/retry.svg";
            SCHEDULE, "Schedule",
                "/assets/icons/color/platform/schedule.svg",
                "/assets/icons/mono/platform/schedule.svg",
                "/assets/icons/color-on-dark/platform/schedule.svg",
                "/assets/icons/small/platform/schedule.svg",
                "/assets/icons/small-on-dark/platform/schedule.svg";
            ENVIRONMENTS, "Environments",
                "/assets/icons/color/platform/environments.svg",
                "/assets/icons/mono/platform/environments.svg",
                "/assets/icons/color-on-dark/platform/environments.svg",
                "/assets/icons/small/platform/environments.svg",
                "/assets/icons/small-on-dark/platform/environments.svg";
            SETTINGS, "Settings",
                "/assets/icons/color/platform/settings.svg",
                "/assets/icons/mono/platform/settings.svg",
                "/assets/icons/color-on-dark/platform/settings.svg",
                "/assets/icons/small/platform/settings.svg",
                "/assets/icons/small-on-dark/platform/settings.svg";
            RUN, "Run",
                "/assets/icons/color/platform/run.svg",
                "/assets/icons/mono/platform/run.svg",
                "/assets/icons/color-on-dark/platform/run.svg",
                "/assets/icons/small/platform/run.svg",
                "/assets/icons/small-on-dark/platform/run.svg";
            PAUSE, "Pause",
                "/assets/icons/color/platform/pause.svg",
                "/assets/icons/mono/platform/pause.svg",
                "/assets/icons/color-on-dark/platform/pause.svg",
                "/assets/icons/small/platform/pause.svg",
                "/assets/icons/small-on-dark/platform/pause.svg";
            SUCCESS, "Success",
                "/assets/icons/color/platform/success.svg",
                "/assets/icons/mono/platform/success.svg",
                "/assets/icons/color-on-dark/platform/success.svg",
                "/assets/icons/small/platform/success.svg",
                "/assets/icons/small-on-dark/platform/success.svg";
            FAILURE, "Failure",
                "/assets/icons/color/platform/failure.svg",
                "/assets/icons/mono/platform/failure.svg",
                "/assets/icons/color-on-dark/platform/failure.svg",
                "/assets/icons/small/platform/failure.svg",
                "/assets/icons/small-on-dark/platform/failure.svg";
        }
    }
    PATTERN_GROUPS {
        "Integration styles" => {
            FILE_TRANSFER, "File Transfer",
                "/assets/icons/color/patterns/integration-styles/file-transfer.svg",
                "/assets/icons/mono/patterns/integration-styles/file-transfer.svg",
                "/assets/icons/color-on-dark/patterns/integration-styles/file-transfer.svg",
                "/assets/icons/small/patterns/integration-styles/file-transfer.svg",
                "/assets/icons/small-on-dark/patterns/integration-styles/file-transfer.svg";
            SHARED_DATABASE, "Shared Database",
                "/assets/icons/color/patterns/integration-styles/shared-database.svg",
                "/assets/icons/mono/patterns/integration-styles/shared-database.svg",
                "/assets/icons/color-on-dark/patterns/integration-styles/shared-database.svg",
                "/assets/icons/small/patterns/integration-styles/shared-database.svg",
                "/assets/icons/small-on-dark/patterns/integration-styles/shared-database.svg";
            REMOTE_PROCEDURE_INVOCATION, "Remote Procedure Invocation",
                "/assets/icons/color/patterns/integration-styles/remote-procedure-invocation.svg",
                "/assets/icons/mono/patterns/integration-styles/remote-procedure-invocation.svg",
                "/assets/icons/color-on-dark/patterns/integration-styles/remote-procedure-invocation.svg",
                "/assets/icons/small/patterns/integration-styles/remote-procedure-invocation.svg",
                "/assets/icons/small-on-dark/patterns/integration-styles/remote-procedure-invocation.svg";
            MESSAGING, "Messaging",
                "/assets/icons/color/patterns/integration-styles/messaging.svg",
                "/assets/icons/mono/patterns/integration-styles/messaging.svg",
                "/assets/icons/color-on-dark/patterns/integration-styles/messaging.svg",
                "/assets/icons/small/patterns/integration-styles/messaging.svg",
                "/assets/icons/small-on-dark/patterns/integration-styles/messaging.svg";
        }
        "Messaging systems" => {
            MESSAGE_CHANNEL, "Message Channel",
                "/assets/icons/color/patterns/messaging-systems/message-channel.svg",
                "/assets/icons/mono/patterns/messaging-systems/message-channel.svg",
                "/assets/icons/color-on-dark/patterns/messaging-systems/message-channel.svg",
                "/assets/icons/small/patterns/messaging-systems/message-channel.svg",
                "/assets/icons/small-on-dark/patterns/messaging-systems/message-channel.svg";
            MESSAGE, "Message",
                "/assets/icons/color/patterns/messaging-systems/message.svg",
                "/assets/icons/mono/patterns/messaging-systems/message.svg",
                "/assets/icons/color-on-dark/patterns/messaging-systems/message.svg",
                "/assets/icons/small/patterns/messaging-systems/message.svg",
                "/assets/icons/small-on-dark/patterns/messaging-systems/message.svg";
            PIPES_AND_FILTERS, "Pipes and Filters",
                "/assets/icons/color/patterns/messaging-systems/pipes-and-filters.svg",
                "/assets/icons/mono/patterns/messaging-systems/pipes-and-filters.svg",
                "/assets/icons/color-on-dark/patterns/messaging-systems/pipes-and-filters.svg",
                "/assets/icons/small/patterns/messaging-systems/pipes-and-filters.svg",
                "/assets/icons/small-on-dark/patterns/messaging-systems/pipes-and-filters.svg";
            MESSAGE_ROUTER, "Message Router",
                "/assets/icons/color/patterns/messaging-systems/message-router.svg",
                "/assets/icons/mono/patterns/messaging-systems/message-router.svg",
                "/assets/icons/color-on-dark/patterns/messaging-systems/message-router.svg",
                "/assets/icons/small/patterns/messaging-systems/message-router.svg",
                "/assets/icons/small-on-dark/patterns/messaging-systems/message-router.svg";
            MESSAGE_TRANSLATOR, "Message Translator",
                "/assets/icons/color/patterns/messaging-systems/message-translator.svg",
                "/assets/icons/mono/patterns/messaging-systems/message-translator.svg",
                "/assets/icons/color-on-dark/patterns/messaging-systems/message-translator.svg",
                "/assets/icons/small/patterns/messaging-systems/message-translator.svg",
                "/assets/icons/small-on-dark/patterns/messaging-systems/message-translator.svg";
            MESSAGE_ENDPOINT, "Message Endpoint",
                "/assets/icons/color/patterns/messaging-systems/message-endpoint.svg",
                "/assets/icons/mono/patterns/messaging-systems/message-endpoint.svg",
                "/assets/icons/color-on-dark/patterns/messaging-systems/message-endpoint.svg",
                "/assets/icons/small/patterns/messaging-systems/message-endpoint.svg",
                "/assets/icons/small-on-dark/patterns/messaging-systems/message-endpoint.svg";
        }
        "Messaging channels" => {
            POINT_TO_POINT_CHANNEL, "Point-to-Point Channel",
                "/assets/icons/color/patterns/messaging-channels/point-to-point-channel.svg",
                "/assets/icons/mono/patterns/messaging-channels/point-to-point-channel.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/point-to-point-channel.svg",
                "/assets/icons/small/patterns/messaging-channels/point-to-point-channel.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/point-to-point-channel.svg";
            PUBLISH_SUBSCRIBE_CHANNEL, "Publish-Subscribe Channel",
                "/assets/icons/color/patterns/messaging-channels/publish-subscribe-channel.svg",
                "/assets/icons/mono/patterns/messaging-channels/publish-subscribe-channel.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/publish-subscribe-channel.svg",
                "/assets/icons/small/patterns/messaging-channels/publish-subscribe-channel.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/publish-subscribe-channel.svg";
            DATATYPE_CHANNEL, "Datatype Channel",
                "/assets/icons/color/patterns/messaging-channels/datatype-channel.svg",
                "/assets/icons/mono/patterns/messaging-channels/datatype-channel.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/datatype-channel.svg",
                "/assets/icons/small/patterns/messaging-channels/datatype-channel.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/datatype-channel.svg";
            INVALID_MESSAGE_CHANNEL, "Invalid Message Channel",
                "/assets/icons/color/patterns/messaging-channels/invalid-message-channel.svg",
                "/assets/icons/mono/patterns/messaging-channels/invalid-message-channel.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/invalid-message-channel.svg",
                "/assets/icons/small/patterns/messaging-channels/invalid-message-channel.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/invalid-message-channel.svg";
            DEAD_LETTER_CHANNEL, "Dead Letter Channel",
                "/assets/icons/color/patterns/messaging-channels/dead-letter-channel.svg",
                "/assets/icons/mono/patterns/messaging-channels/dead-letter-channel.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/dead-letter-channel.svg",
                "/assets/icons/small/patterns/messaging-channels/dead-letter-channel.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/dead-letter-channel.svg";
            GUARANTEED_DELIVERY, "Guaranteed Delivery",
                "/assets/icons/color/patterns/messaging-channels/guaranteed-delivery.svg",
                "/assets/icons/mono/patterns/messaging-channels/guaranteed-delivery.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/guaranteed-delivery.svg",
                "/assets/icons/small/patterns/messaging-channels/guaranteed-delivery.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/guaranteed-delivery.svg";
            CHANNEL_ADAPTER, "Channel Adapter",
                "/assets/icons/color/patterns/messaging-channels/channel-adapter.svg",
                "/assets/icons/mono/patterns/messaging-channels/channel-adapter.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/channel-adapter.svg",
                "/assets/icons/small/patterns/messaging-channels/channel-adapter.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/channel-adapter.svg";
            MESSAGING_BRIDGE, "Messaging Bridge",
                "/assets/icons/color/patterns/messaging-channels/messaging-bridge.svg",
                "/assets/icons/mono/patterns/messaging-channels/messaging-bridge.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/messaging-bridge.svg",
                "/assets/icons/small/patterns/messaging-channels/messaging-bridge.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/messaging-bridge.svg";
            MESSAGE_BUS, "Message Bus",
                "/assets/icons/color/patterns/messaging-channels/message-bus.svg",
                "/assets/icons/mono/patterns/messaging-channels/message-bus.svg",
                "/assets/icons/color-on-dark/patterns/messaging-channels/message-bus.svg",
                "/assets/icons/small/patterns/messaging-channels/message-bus.svg",
                "/assets/icons/small-on-dark/patterns/messaging-channels/message-bus.svg";
        }
        "Message construction" => {
            COMMAND_MESSAGE, "Command Message",
                "/assets/icons/color/patterns/message-construction/command-message.svg",
                "/assets/icons/mono/patterns/message-construction/command-message.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/command-message.svg",
                "/assets/icons/small/patterns/message-construction/command-message.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/command-message.svg";
            DOCUMENT_MESSAGE, "Document Message",
                "/assets/icons/color/patterns/message-construction/document-message.svg",
                "/assets/icons/mono/patterns/message-construction/document-message.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/document-message.svg",
                "/assets/icons/small/patterns/message-construction/document-message.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/document-message.svg";
            EVENT_MESSAGE, "Event Message",
                "/assets/icons/color/patterns/message-construction/event-message.svg",
                "/assets/icons/mono/patterns/message-construction/event-message.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/event-message.svg",
                "/assets/icons/small/patterns/message-construction/event-message.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/event-message.svg";
            REQUEST_REPLY, "Request-Reply",
                "/assets/icons/color/patterns/message-construction/request-reply.svg",
                "/assets/icons/mono/patterns/message-construction/request-reply.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/request-reply.svg",
                "/assets/icons/small/patterns/message-construction/request-reply.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/request-reply.svg";
            RETURN_ADDRESS, "Return Address",
                "/assets/icons/color/patterns/message-construction/return-address.svg",
                "/assets/icons/mono/patterns/message-construction/return-address.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/return-address.svg",
                "/assets/icons/small/patterns/message-construction/return-address.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/return-address.svg";
            CORRELATION_IDENTIFIER, "Correlation Identifier",
                "/assets/icons/color/patterns/message-construction/correlation-identifier.svg",
                "/assets/icons/mono/patterns/message-construction/correlation-identifier.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/correlation-identifier.svg",
                "/assets/icons/small/patterns/message-construction/correlation-identifier.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/correlation-identifier.svg";
            MESSAGE_SEQUENCE, "Message Sequence",
                "/assets/icons/color/patterns/message-construction/message-sequence.svg",
                "/assets/icons/mono/patterns/message-construction/message-sequence.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/message-sequence.svg",
                "/assets/icons/small/patterns/message-construction/message-sequence.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/message-sequence.svg";
            MESSAGE_EXPIRATION, "Message Expiration",
                "/assets/icons/color/patterns/message-construction/message-expiration.svg",
                "/assets/icons/mono/patterns/message-construction/message-expiration.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/message-expiration.svg",
                "/assets/icons/small/patterns/message-construction/message-expiration.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/message-expiration.svg";
            FORMAT_INDICATOR, "Format Indicator",
                "/assets/icons/color/patterns/message-construction/format-indicator.svg",
                "/assets/icons/mono/patterns/message-construction/format-indicator.svg",
                "/assets/icons/color-on-dark/patterns/message-construction/format-indicator.svg",
                "/assets/icons/small/patterns/message-construction/format-indicator.svg",
                "/assets/icons/small-on-dark/patterns/message-construction/format-indicator.svg";
        }
        "Message routing" => {
            CONTENT_BASED_ROUTER, "Content-Based Router",
                "/assets/icons/color/patterns/message-routing/content-based-router.svg",
                "/assets/icons/mono/patterns/message-routing/content-based-router.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/content-based-router.svg",
                "/assets/icons/small/patterns/message-routing/content-based-router.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/content-based-router.svg";
            MESSAGE_FILTER, "Message Filter",
                "/assets/icons/color/patterns/message-routing/message-filter.svg",
                "/assets/icons/mono/patterns/message-routing/message-filter.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/message-filter.svg",
                "/assets/icons/small/patterns/message-routing/message-filter.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/message-filter.svg";
            DYNAMIC_ROUTER, "Dynamic Router",
                "/assets/icons/color/patterns/message-routing/dynamic-router.svg",
                "/assets/icons/mono/patterns/message-routing/dynamic-router.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/dynamic-router.svg",
                "/assets/icons/small/patterns/message-routing/dynamic-router.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/dynamic-router.svg";
            RECIPIENT_LIST, "Recipient List",
                "/assets/icons/color/patterns/message-routing/recipient-list.svg",
                "/assets/icons/mono/patterns/message-routing/recipient-list.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/recipient-list.svg",
                "/assets/icons/small/patterns/message-routing/recipient-list.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/recipient-list.svg";
            SPLITTER, "Splitter",
                "/assets/icons/color/patterns/message-routing/splitter.svg",
                "/assets/icons/mono/patterns/message-routing/splitter.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/splitter.svg",
                "/assets/icons/small/patterns/message-routing/splitter.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/splitter.svg";
            AGGREGATOR, "Aggregator",
                "/assets/icons/color/patterns/message-routing/aggregator.svg",
                "/assets/icons/mono/patterns/message-routing/aggregator.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/aggregator.svg",
                "/assets/icons/small/patterns/message-routing/aggregator.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/aggregator.svg";
            RESEQUENCER, "Resequencer",
                "/assets/icons/color/patterns/message-routing/resequencer.svg",
                "/assets/icons/mono/patterns/message-routing/resequencer.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/resequencer.svg",
                "/assets/icons/small/patterns/message-routing/resequencer.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/resequencer.svg";
            COMPOSED_MESSAGE_PROCESSOR, "Composed Message Processor",
                "/assets/icons/color/patterns/message-routing/composed-message-processor.svg",
                "/assets/icons/mono/patterns/message-routing/composed-message-processor.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/composed-message-processor.svg",
                "/assets/icons/small/patterns/message-routing/composed-message-processor.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/composed-message-processor.svg";
            SCATTER_GATHER, "Scatter-Gather",
                "/assets/icons/color/patterns/message-routing/scatter-gather.svg",
                "/assets/icons/mono/patterns/message-routing/scatter-gather.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/scatter-gather.svg",
                "/assets/icons/small/patterns/message-routing/scatter-gather.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/scatter-gather.svg";
            ROUTING_SLIP, "Routing Slip",
                "/assets/icons/color/patterns/message-routing/routing-slip.svg",
                "/assets/icons/mono/patterns/message-routing/routing-slip.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/routing-slip.svg",
                "/assets/icons/small/patterns/message-routing/routing-slip.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/routing-slip.svg";
            PROCESS_MANAGER, "Process Manager",
                "/assets/icons/color/patterns/message-routing/process-manager.svg",
                "/assets/icons/mono/patterns/message-routing/process-manager.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/process-manager.svg",
                "/assets/icons/small/patterns/message-routing/process-manager.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/process-manager.svg";
            MESSAGE_BROKER, "Message Broker",
                "/assets/icons/color/patterns/message-routing/message-broker.svg",
                "/assets/icons/mono/patterns/message-routing/message-broker.svg",
                "/assets/icons/color-on-dark/patterns/message-routing/message-broker.svg",
                "/assets/icons/small/patterns/message-routing/message-broker.svg",
                "/assets/icons/small-on-dark/patterns/message-routing/message-broker.svg";
        }
        "Message transformation" => {
            ENVELOPE_WRAPPER, "Envelope Wrapper",
                "/assets/icons/color/patterns/message-transformation/envelope-wrapper.svg",
                "/assets/icons/mono/patterns/message-transformation/envelope-wrapper.svg",
                "/assets/icons/color-on-dark/patterns/message-transformation/envelope-wrapper.svg",
                "/assets/icons/small/patterns/message-transformation/envelope-wrapper.svg",
                "/assets/icons/small-on-dark/patterns/message-transformation/envelope-wrapper.svg";
            CONTENT_ENRICHER, "Content Enricher",
                "/assets/icons/color/patterns/message-transformation/content-enricher.svg",
                "/assets/icons/mono/patterns/message-transformation/content-enricher.svg",
                "/assets/icons/color-on-dark/patterns/message-transformation/content-enricher.svg",
                "/assets/icons/small/patterns/message-transformation/content-enricher.svg",
                "/assets/icons/small-on-dark/patterns/message-transformation/content-enricher.svg";
            CONTENT_FILTER, "Content Filter",
                "/assets/icons/color/patterns/message-transformation/content-filter.svg",
                "/assets/icons/mono/patterns/message-transformation/content-filter.svg",
                "/assets/icons/color-on-dark/patterns/message-transformation/content-filter.svg",
                "/assets/icons/small/patterns/message-transformation/content-filter.svg",
                "/assets/icons/small-on-dark/patterns/message-transformation/content-filter.svg";
            CLAIM_CHECK, "Claim Check",
                "/assets/icons/color/patterns/message-transformation/claim-check.svg",
                "/assets/icons/mono/patterns/message-transformation/claim-check.svg",
                "/assets/icons/color-on-dark/patterns/message-transformation/claim-check.svg",
                "/assets/icons/small/patterns/message-transformation/claim-check.svg",
                "/assets/icons/small-on-dark/patterns/message-transformation/claim-check.svg";
            NORMALIZER, "Normalizer",
                "/assets/icons/color/patterns/message-transformation/normalizer.svg",
                "/assets/icons/mono/patterns/message-transformation/normalizer.svg",
                "/assets/icons/color-on-dark/patterns/message-transformation/normalizer.svg",
                "/assets/icons/small/patterns/message-transformation/normalizer.svg",
                "/assets/icons/small-on-dark/patterns/message-transformation/normalizer.svg";
            CANONICAL_DATA_MODEL, "Canonical Data Model",
                "/assets/icons/color/patterns/message-transformation/canonical-data-model.svg",
                "/assets/icons/mono/patterns/message-transformation/canonical-data-model.svg",
                "/assets/icons/color-on-dark/patterns/message-transformation/canonical-data-model.svg",
                "/assets/icons/small/patterns/message-transformation/canonical-data-model.svg",
                "/assets/icons/small-on-dark/patterns/message-transformation/canonical-data-model.svg";
        }
        "Messaging endpoints" => {
            MESSAGING_GATEWAY, "Messaging Gateway",
                "/assets/icons/color/patterns/messaging-endpoints/messaging-gateway.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/messaging-gateway.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/messaging-gateway.svg",
                "/assets/icons/small/patterns/messaging-endpoints/messaging-gateway.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/messaging-gateway.svg";
            MESSAGING_MAPPER, "Messaging Mapper",
                "/assets/icons/color/patterns/messaging-endpoints/messaging-mapper.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/messaging-mapper.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/messaging-mapper.svg",
                "/assets/icons/small/patterns/messaging-endpoints/messaging-mapper.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/messaging-mapper.svg";
            TRANSACTIONAL_CLIENT, "Transactional Client",
                "/assets/icons/color/patterns/messaging-endpoints/transactional-client.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/transactional-client.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/transactional-client.svg",
                "/assets/icons/small/patterns/messaging-endpoints/transactional-client.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/transactional-client.svg";
            POLLING_CONSUMER, "Polling Consumer",
                "/assets/icons/color/patterns/messaging-endpoints/polling-consumer.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/polling-consumer.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/polling-consumer.svg",
                "/assets/icons/small/patterns/messaging-endpoints/polling-consumer.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/polling-consumer.svg";
            EVENT_DRIVEN_CONSUMER, "Event-Driven Consumer",
                "/assets/icons/color/patterns/messaging-endpoints/event-driven-consumer.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/event-driven-consumer.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/event-driven-consumer.svg",
                "/assets/icons/small/patterns/messaging-endpoints/event-driven-consumer.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/event-driven-consumer.svg";
            COMPETING_CONSUMERS, "Competing Consumers",
                "/assets/icons/color/patterns/messaging-endpoints/competing-consumers.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/competing-consumers.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/competing-consumers.svg",
                "/assets/icons/small/patterns/messaging-endpoints/competing-consumers.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/competing-consumers.svg";
            MESSAGE_DISPATCHER, "Message Dispatcher",
                "/assets/icons/color/patterns/messaging-endpoints/message-dispatcher.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/message-dispatcher.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/message-dispatcher.svg",
                "/assets/icons/small/patterns/messaging-endpoints/message-dispatcher.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/message-dispatcher.svg";
            SELECTIVE_CONSUMER, "Selective Consumer",
                "/assets/icons/color/patterns/messaging-endpoints/selective-consumer.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/selective-consumer.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/selective-consumer.svg",
                "/assets/icons/small/patterns/messaging-endpoints/selective-consumer.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/selective-consumer.svg";
            DURABLE_SUBSCRIBER, "Durable Subscriber",
                "/assets/icons/color/patterns/messaging-endpoints/durable-subscriber.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/durable-subscriber.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/durable-subscriber.svg",
                "/assets/icons/small/patterns/messaging-endpoints/durable-subscriber.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/durable-subscriber.svg";
            IDEMPOTENT_RECEIVER, "Idempotent Receiver",
                "/assets/icons/color/patterns/messaging-endpoints/idempotent-receiver.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/idempotent-receiver.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/idempotent-receiver.svg",
                "/assets/icons/small/patterns/messaging-endpoints/idempotent-receiver.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/idempotent-receiver.svg";
            SERVICE_ACTIVATOR, "Service Activator",
                "/assets/icons/color/patterns/messaging-endpoints/service-activator.svg",
                "/assets/icons/mono/patterns/messaging-endpoints/service-activator.svg",
                "/assets/icons/color-on-dark/patterns/messaging-endpoints/service-activator.svg",
                "/assets/icons/small/patterns/messaging-endpoints/service-activator.svg",
                "/assets/icons/small-on-dark/patterns/messaging-endpoints/service-activator.svg";
        }
        "System management" => {
            CONTROL_BUS, "Control Bus",
                "/assets/icons/color/patterns/system-management/control-bus.svg",
                "/assets/icons/mono/patterns/system-management/control-bus.svg",
                "/assets/icons/color-on-dark/patterns/system-management/control-bus.svg",
                "/assets/icons/small/patterns/system-management/control-bus.svg",
                "/assets/icons/small-on-dark/patterns/system-management/control-bus.svg";
            DETOUR, "Detour",
                "/assets/icons/color/patterns/system-management/detour.svg",
                "/assets/icons/mono/patterns/system-management/detour.svg",
                "/assets/icons/color-on-dark/patterns/system-management/detour.svg",
                "/assets/icons/small/patterns/system-management/detour.svg",
                "/assets/icons/small-on-dark/patterns/system-management/detour.svg";
            WIRE_TAP, "Wire Tap",
                "/assets/icons/color/patterns/system-management/wire-tap.svg",
                "/assets/icons/mono/patterns/system-management/wire-tap.svg",
                "/assets/icons/color-on-dark/patterns/system-management/wire-tap.svg",
                "/assets/icons/small/patterns/system-management/wire-tap.svg",
                "/assets/icons/small-on-dark/patterns/system-management/wire-tap.svg";
            MESSAGE_HISTORY, "Message History",
                "/assets/icons/color/patterns/system-management/message-history.svg",
                "/assets/icons/mono/patterns/system-management/message-history.svg",
                "/assets/icons/color-on-dark/patterns/system-management/message-history.svg",
                "/assets/icons/small/patterns/system-management/message-history.svg",
                "/assets/icons/small-on-dark/patterns/system-management/message-history.svg";
            MESSAGE_STORE, "Message Store",
                "/assets/icons/color/patterns/system-management/message-store.svg",
                "/assets/icons/mono/patterns/system-management/message-store.svg",
                "/assets/icons/color-on-dark/patterns/system-management/message-store.svg",
                "/assets/icons/small/patterns/system-management/message-store.svg",
                "/assets/icons/small-on-dark/patterns/system-management/message-store.svg";
            SMART_PROXY, "Smart Proxy",
                "/assets/icons/color/patterns/system-management/smart-proxy.svg",
                "/assets/icons/mono/patterns/system-management/smart-proxy.svg",
                "/assets/icons/color-on-dark/patterns/system-management/smart-proxy.svg",
                "/assets/icons/small/patterns/system-management/smart-proxy.svg",
                "/assets/icons/small-on-dark/patterns/system-management/smart-proxy.svg";
            TEST_MESSAGE, "Test Message",
                "/assets/icons/color/patterns/system-management/test-message.svg",
                "/assets/icons/mono/patterns/system-management/test-message.svg",
                "/assets/icons/color-on-dark/patterns/system-management/test-message.svg",
                "/assets/icons/small/patterns/system-management/test-message.svg",
                "/assets/icons/small-on-dark/patterns/system-management/test-message.svg";
            CHANNEL_PURGER, "Channel Purger",
                "/assets/icons/color/patterns/system-management/channel-purger.svg",
                "/assets/icons/mono/patterns/system-management/channel-purger.svg",
                "/assets/icons/color-on-dark/patterns/system-management/channel-purger.svg",
                "/assets/icons/small/patterns/system-management/channel-purger.svg",
                "/assets/icons/small-on-dark/patterns/system-management/channel-purger.svg";
        }
    }
}
