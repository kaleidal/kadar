use std::collections::HashMap;

use futures_util::{StreamExt, stream};
use sabine::BridgeEventEmitter;
use zbus::{Connection, OwnedVariant, Proxy, fdo::PropertiesProxy};

use super::{LUFT, Luft};

const KESTREL: &str = "com.lantharos.Kestrel";
const APPEARANCE_PATH: &str = "/com/lantharos/Kestrel/Appearance";
const APPEARANCE: &str = "com.lantharos.Kestrel.Appearance";
const SETTINGS_NAMESPACE: &str = "com.lantharos.kestrel";
const ROUNDED_CORNERS: &str = "rounded-window-corners";

async fn appearance(connection: &Connection) -> zbus::Result<Proxy<'static>> {
    Proxy::new(connection, KESTREL, APPEARANCE_PATH, APPEARANCE).await
}

async fn settings(connection: &Connection) -> zbus::Result<Proxy<'static>> {
    Proxy::new(
        connection,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )
    .await
}

async fn read(appearance: &Proxy<'_>, settings: &Proxy<'_>) -> Option<Luft> {
    let accent: String = appearance.get_property("AccentColor").await.ok()?;
    if accent.is_empty() {
        return None;
    }
    let rounded = settings
        .call::<_, _, OwnedVariant>("ReadOne", &(SETTINGS_NAMESPACE, ROUNDED_CORNERS))
        .await
        .ok()
        .and_then(|value| bool::try_from(value).ok())
        .unwrap_or(true);
    Some(Luft {
        light: appearance
            .get_property::<HashMap<String, String>>("LightColors")
            .await
            .ok()?,
        dark: appearance
            .get_property::<HashMap<String, String>>("DarkColors")
            .await
            .ok()?,
        pure_black: appearance.get_property("PureBlack").await.ok()?,
        square: !rounded,
    })
}

pub async fn current() -> Option<Luft> {
    let connection = Connection::session().await.ok()?;
    read(
        &appearance(&connection).await.ok()?,
        &settings(&connection).await.ok()?,
    )
    .await
}

pub async fn watch(events: BridgeEventEmitter) {
    let Ok(connection) = Connection::session().await else {
        return;
    };
    let (Ok(appearance), Ok(settings)) =
        (appearance(&connection).await, settings(&connection).await)
    else {
        return;
    };
    let Ok(properties) = PropertiesProxy::builder(&connection)
        .destination(KESTREL)
        .path(APPEARANCE_PATH)
        .build()
        .await
    else {
        return;
    };
    let (Ok(palette), Ok(corners)) = (
        properties.receive_properties_changed().await,
        settings.receive_signal("SettingChanged").await,
    ) else {
        return;
    };
    let mut changes = stream::select(palette.map(|_| ()), corners.map(|_| ()));
    let mut shown = None;
    loop {
        let luft = read(&appearance, &settings).await;
        if luft != shown {
            events.set_square_corners(luft.as_ref().is_some_and(|luft| luft.square));
            if let Some(luft) = &luft {
                events.send(&LUFT, luft);
            }
            shown = luft;
        }
        if changes.next().await.is_none() {
            return;
        }
    }
}
