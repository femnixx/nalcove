//! Tab 14 — Network / Wi-Fi. Radio toggle, current connection, nearby
//! SSIDs, PSK / Enterprise (802.1X) connect and saved-profile editor.
//! Ported from `ConnectTab.qml` using NetworkManager over D-Bus via
//! crabshell-services. All D-Bus calls are already asynchronous off the
//! UI thread.

use crate::icons::Icon;
use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::m3_card;
use crabshell::prelude::*;

const LEFT_CARD_W: f32 = 330.0;

pub fn network_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let right_card_w = layout.content_width - LEFT_CARD_W - PANE_GAP;
    let wifi_row_w = right_card_w - 2.0 * CARD_PADDING;
    let network = cx.network();
    let devices = network.devices();
    let wifi_networks = network.wifi_networks();
    let saved_connections = network.saved_connections();

    // --- Single source of truth: Wi-Fi radio state -----------------------
    let wifi_enabled = network.wifi_enabled();

    // --- UI state ---------------------------------------------------------
    let scanning = cx.signal(false);
    let auth_mode = cx.signal("PSK / Simple".to_string());
    let selected_ssid = cx.signal(String::new());
    let ssid_input = cx.signal(String::new());
    crate::notch::track_text(cx, ssid_input.clone());
    let password = cx.signal(String::new());
    let show_password = cx.signal(false);
    let show_static_ip = cx.signal(false);
    let status_msg = cx.signal(String::new());

    // Enterprise (802.1X) profile fields.
    let eap_method = cx.signal("peap".to_string());
    let phase2 = cx.signal("mschapv2".to_string());
    let identity = cx.signal(String::new());
    let anonymous_identity = cx.signal(String::new());
    let eap_password = cx.signal(String::new());
    let show_eap_password = cx.signal(false);
    let ca_cert = cx.signal(String::new());
    let domain_suffix = cx.signal(String::new());
    let client_cert = cx.signal(String::new());
    let private_key = cx.signal(String::new());

    // Advanced profile settings.
    let autoconnect = cx.signal(true);
    let autoconnect_priority = cx.signal(0);
    let ipv4_manual = cx.signal(false);
    let ipv4_ip = cx.signal(String::new());
    let ipv4_gateway = cx.signal(String::new());
    let ipv4_dns = cx.signal(String::new());
    let mac_mode = cx.signal("preserve".to_string());

    // --- Derived state ----------------------------------------------------
    let wifi_device = cx.memo(move || {
        devices.with(|list| list.iter().find(|d| d.kind == NetworkKind::Wifi).cloned())
    });

    let device_path = cx
        .memo(move || wifi_device.with(|d| d.as_ref().map(|d| d.path.clone()).unwrap_or_default()));

    let selected_network = cx.memo(move || {
        let sel = selected_ssid.get();
        if sel.is_empty() {
            None
        } else {
            wifi_networks.get().iter().find(|n| n.ssid == sel).cloned()
        }
    });

    let is_connected =
        cx.memo(move || selected_network.with(|n| n.as_ref().map_or(false, |n| n.connected)));

    let security = cx.memo(move || {
        selected_network.with(|n| {
            n.as_ref()
                .map(|n| n.security)
                .unwrap_or(WifiSecurity::Unknown)
        })
    });

    let is_open = cx.memo(move || {
        matches!(
            security.get(),
            WifiSecurity::Open | WifiSecurity::Owe | WifiSecurity::Unknown
        )
    });

    let is_personal = cx.memo(move || {
        matches!(
            security.get(),
            WifiSecurity::Wep | WifiSecurity::WpaPsk | WifiSecurity::Wpa2Psk | WifiSecurity::Sae
        )
    });

    let active_network = cx.memo(move || wifi_networks.get().iter().find(|n| n.connected).cloned());

    let current_connection = cx.memo(move || {
        wifi_device.with(|d| {
            d.as_ref().and_then(|d| {
                if d.state == NetworkState::Connected {
                    Some(d.connection.clone())
                } else {
                    None
                }
            })
        })
    });

    let is_connecting = cx.memo(move || {
        wifi_device.with(|d| {
            d.as_ref()
                .map_or(false, |d| d.state == NetworkState::Connecting)
        })
    });

    let active_device = cx.memo(move || {
        devices.with(|list| {
            list.iter()
                .find(|d| d.kind == NetworkKind::Wifi && d.state == NetworkState::Connected)
                .or_else(|| list.iter().find(|d| d.state == NetworkState::Connected))
                .cloned()
        })
    });

    let active_title = cx.memo(move || {
        if let Some(net) = active_network.get() {
            net.ssid.clone()
        } else {
            active_device.with(|d| {
                d.as_ref()
                    .map(|d| d.interface.clone())
                    .unwrap_or_else(|| "Not connected".to_string())
            })
        }
    });

    let active_detail = cx.memo(move || {
        let ip = active_device.with(|d| {
            d.as_ref()
                .map(|d| d.ipv4_address.clone())
                .unwrap_or_default()
        });
        if !ip.is_empty() {
            ip
        } else {
            current_connection
                .get()
                .unwrap_or_else(|| "No active network".to_string())
        }
    });

    // Clean up stale selection if the chosen SSID vanishes after a rescan.
    let nets_cleanup = wifi_networks.clone();
    let sel_cleanup = selected_ssid.clone();
    cx.effect(move || {
        let nets = nets_cleanup.get();
        let sel = sel_cleanup.get();
        if !sel.is_empty() && !nets.iter().any(|n| n.ssid == sel) {
            sel_cleanup.set(String::new());
        }
    });

    // --- Actions ----------------------------------------------------------
    let toggle_wifi = {
        let network = network.clone();
        move |_cx: &Cx| {
            network.set_wifi_enabled(!wifi_enabled.get());
        }
    };

    let rescan = {
        let network = network.clone();
        let scanning = scanning.clone();
        let device_path = device_path.clone();
        move |_cx: &Cx| {
            scanning.set(true);
            let dev = device_path.get();
            if !dev.is_empty() {
                network.scan(&dev);
            }
            let scanning2 = scanning.clone();
            _cx.after(std::time::Duration::from_secs(3), move || {
                scanning2.set(false);
            });
        }
    };

    let connect = {
        let network = network.clone();
        let selected_network = selected_network.clone();
        let password = password.clone();
        let auth_mode = auth_mode.clone();
        let is_open = is_open.clone();
        let is_personal = is_personal.clone();
        let status_msg = status_msg.clone();
        move |_cx: &Cx| {
            let net = match selected_network.get() {
                Some(n) => n,
                None => return,
            };
            let ssid = net.ssid.clone();
            status_msg.set(format!("Connecting to {ssid}…"));
            let password = if is_open.get() {
                None
            } else if auth_mode.get() == "Enterprise" {
                None
            } else if is_personal.get() {
                let psk = password.get();
                if psk.is_empty() {
                    status_msg.set("Enter a password".to_string());
                    return;
                }
                Some(psk)
            } else {
                None
            };
            network.connect(&net, password.as_deref());
        }
    };

    let disconnect = {
        let network = network.clone();
        let device_path = device_path.clone();
        let selected_ssid = selected_ssid.clone();
        let status_msg = status_msg.clone();
        move |_cx: &Cx| {
            let dev = device_path.get();
            if !dev.is_empty() {
                network.disconnect(&dev);
            }
            let ssid = selected_ssid.get();
            if !ssid.is_empty() {
                status_msg.set(format!("Disconnected from {ssid}"));
            }
            selected_ssid.set(String::new());
        }
    };

    let disconnect_active = {
        let network = network.clone();
        let active_device = active_device.clone();
        let selected_ssid = selected_ssid.clone();
        let status_msg = status_msg.clone();
        let device_path = device_path.clone();
        move |_cx: &Cx| {
            let dev = active_device.with(|d| {
                d.as_ref()
                    .map(|d| d.path.clone())
                    .unwrap_or_else(|| device_path.get())
            });
            if !dev.is_empty() {
                network.disconnect(&dev);
            }
            let ssid = selected_ssid.get();
            if !ssid.is_empty() {
                status_msg.set(format!("Disconnected from {ssid}"));
            }
            selected_ssid.set(String::new());
        }
    };

    let forget = {
        let network = network.clone();
        let saved_connections = saved_connections.clone();
        let selected_ssid = selected_ssid.clone();
        let status_msg = status_msg.clone();
        move |_cx: &Cx| {
            let ssid = selected_ssid.get();
            if ssid.is_empty() {
                return;
            }
            let uuid = saved_connections
                .get()
                .iter()
                .find(|c| c.ssid.as_deref() == Some(&ssid))
                .map(|c| c.uuid.clone());
            if let Some(uuid) = uuid {
                network.forget(&uuid);
                status_msg.set(format!("Forgot {ssid}"));
            }
            selected_ssid.set(String::new());
        }
    };

    let save_profile = {
        let network = network.clone();
        let selected_network = selected_network.clone();
        let identity = identity.clone();
        let anonymous_identity = anonymous_identity.clone();
        let eap_password = eap_password.clone();
        let eap_method = eap_method.clone();
        let phase2 = phase2.clone();
        let domain_suffix = domain_suffix.clone();
        let client_cert = client_cert.clone();
        let private_key = private_key.clone();
        let password = password.clone();
        let autoconnect = autoconnect.clone();
        let autoconnect_priority = autoconnect_priority.clone();
        let ipv4_manual = ipv4_manual.clone();
        let ipv4_ip = ipv4_ip.clone();
        let ipv4_gateway = ipv4_gateway.clone();
        let ipv4_dns = ipv4_dns.clone();
        let mac_mode = mac_mode.clone();
        let auth_mode = auth_mode.clone();
        let is_open = is_open.clone();
        let status_msg = status_msg.clone();
        move |_cx: &Cx| {
            let net = match selected_network.get() {
                Some(n) => n,
                None => return,
            };
            let ssid = net.ssid.clone();
            let mut settings = serde_json::Map::new();

            let mut connection = serde_json::Map::new();
            connection.insert("id".to_string(), serde_json::Value::String(ssid.clone()));
            connection.insert(
                "type".to_string(),
                serde_json::Value::String("802-11-wireless".to_string()),
            );
            connection.insert(
                "autoconnect".to_string(),
                serde_json::Value::Bool(autoconnect.get()),
            );
            connection.insert(
                "autoconnect-priority".to_string(),
                serde_json::Value::Number(autoconnect_priority.get().into()),
            );
            settings.insert(
                "connection".to_string(),
                serde_json::Value::Object(connection),
            );

            let mut wireless = serde_json::Map::new();
            wireless.insert("ssid".to_string(), serde_json::Value::String(ssid.clone()));
            wireless.insert(
                "mode".to_string(),
                serde_json::Value::String("infrastructure".to_string()),
            );
            wireless.insert(
                "cloned-mac-address".to_string(),
                serde_json::Value::String(mac_mode.get()),
            );
            settings.insert(
                "802-11-wireless".to_string(),
                serde_json::Value::Object(wireless),
            );

            if is_open.get() {
                // Open: no security block needed.
            } else if auth_mode.get() == "Enterprise" {
                let mut sec = serde_json::Map::new();
                sec.insert(
                    "key-mgmt".to_string(),
                    serde_json::Value::String("wpa-eap".to_string()),
                );
                let mut eap = serde_json::Map::new();
                eap.insert(
                    "eap".to_string(),
                    serde_json::Value::String(eap_method.get()),
                );
                if eap_method.get() == "peap" || eap_method.get() == "ttls" {
                    eap.insert(
                        "phase2".to_string(),
                        serde_json::Value::String(format!("auth={}", phase2.get())),
                    );
                }
                if !identity.get().is_empty() {
                    eap.insert(
                        "identity".to_string(),
                        serde_json::Value::String(identity.get()),
                    );
                }
                if !anonymous_identity.get().is_empty() {
                    eap.insert(
                        "anonymous-identity".to_string(),
                        serde_json::Value::String(anonymous_identity.get()),
                    );
                }
                if !eap_password.get().is_empty() {
                    eap.insert(
                        "password".to_string(),
                        serde_json::Value::String(eap_password.get()),
                    );
                }
                if !ca_cert.get().is_empty() {
                    eap.insert(
                        "ca-cert".to_string(),
                        serde_json::Value::String(ca_cert.get()),
                    );
                } else {
                    eap.insert("system-ca-certs".to_string(), serde_json::Value::Bool(true));
                }
                if !domain_suffix.get().is_empty() {
                    eap.insert(
                        "domain-suffix-match".to_string(),
                        serde_json::Value::String(domain_suffix.get()),
                    );
                }
                if eap_method.get() == "tls" {
                    if !client_cert.get().is_empty() {
                        eap.insert(
                            "client-cert".to_string(),
                            serde_json::Value::String(client_cert.get()),
                        );
                    }
                    if !private_key.get().is_empty() {
                        eap.insert(
                            "private-key".to_string(),
                            serde_json::Value::String(private_key.get()),
                        );
                    }
                    if !eap_password.get().is_empty() {
                        eap.insert(
                            "private-key-password".to_string(),
                            serde_json::Value::String(eap_password.get()),
                        );
                    }
                }
                sec.insert("802-1x".to_string(), serde_json::Value::Object(eap));
                settings.insert(
                    "802-11-wireless-security".to_string(),
                    serde_json::Value::Object(sec),
                );
            } else {
                let mut sec = serde_json::Map::new();
                sec.insert(
                    "key-mgmt".to_string(),
                    serde_json::Value::String("wpa-psk".to_string()),
                );
                let psk = password.get();
                if !psk.is_empty() {
                    sec.insert("psk".to_string(), serde_json::Value::String(psk));
                }
                settings.insert(
                    "802-11-wireless-security".to_string(),
                    serde_json::Value::Object(sec),
                );
            }

            let mut ipv4 = serde_json::Map::new();
            if ipv4_manual.get() {
                ipv4.insert(
                    "method".to_string(),
                    serde_json::Value::String("manual".to_string()),
                );
                let mut addr = serde_json::Map::new();
                if !ipv4_ip.get().is_empty() {
                    addr.insert(
                        "address".to_string(),
                        serde_json::Value::String(ipv4_ip.get()),
                    );
                }
                if !ipv4_gateway.get().is_empty() {
                    addr.insert(
                        "gateway".to_string(),
                        serde_json::Value::String(ipv4_gateway.get()),
                    );
                }
                if !addr.is_empty() {
                    ipv4.insert(
                        "address-data".to_string(),
                        serde_json::Value::Array(vec![serde_json::Value::Object(addr)]),
                    );
                }
                if !ipv4_dns.get().is_empty() {
                    let dns: serde_json::Value = ipv4_dns
                        .get()
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect::<Vec<_>>()
                        .into();
                    ipv4.insert("dns".to_string(), dns);
                }
            } else {
                ipv4.insert(
                    "method".to_string(),
                    serde_json::Value::String("auto".to_string()),
                );
            }
            settings.insert("ipv4".to_string(), serde_json::Value::Object(ipv4));

            let value = serde_json::Value::Object(settings);
            network.add_connection(&value);
            status_msg.set(format!("Saved profile for {ssid}"));
        }
    };

    let submit = {
        let connect = connect.clone();
        let save_profile = save_profile.clone();
        let auth_mode = auth_mode.clone();
        move |_cx: &Cx| {
            if auth_mode.get() == "Enterprise" {
                save_profile(_cx);
            } else {
                connect(_cx);
            }
        }
    };

    crate::notch::track_text(cx, password.clone());
    crate::notch::track_text(cx, identity.clone());
    crate::notch::track_text(cx, eap_password.clone());
    let build_form_body = {
        let auth_mode = auth_mode.clone();
        let ssid_input = ssid_input.clone();
        let password = password.clone();
        let show_password = show_password.clone();
        let eap_method = eap_method.clone();
        let phase2 = phase2.clone();
        let identity = identity.clone();
        let eap_password = eap_password.clone();
        let show_eap_password = show_eap_password.clone();
        let ca_cert = ca_cert.clone();
        let show_static_ip = show_static_ip.clone();
        let ipv4_manual = ipv4_manual.clone();
        let ipv4_ip = ipv4_ip.clone();
        let ipv4_gateway = ipv4_gateway.clone();
        let ipv4_dns = ipv4_dns.clone();
        let disconnect = disconnect.clone();
        let forget = forget.clone();
        let is_connected = is_connected.clone();
        let status_msg = status_msg.clone();
        move || {
            let auth_mode = auth_mode.clone();
            let ssid_input = ssid_input.clone();
            let password = password.clone();
            let show_password = show_password.clone();
            let eap_method = eap_method.clone();
            let phase2 = phase2.clone();
            let identity = identity.clone();
            let eap_password = eap_password.clone();
            let show_eap_password = show_eap_password.clone();
            let ca_cert = ca_cert.clone();
            let show_static_ip = show_static_ip.clone();
            let ipv4_manual = ipv4_manual.clone();
            let ipv4_ip = ipv4_ip.clone();
            let ipv4_gateway = ipv4_gateway.clone();
            let ipv4_dns = ipv4_dns.clone();
            let disconnect = disconnect.clone();
            let forget = forget.clone();
            let is_connected = is_connected.clone();
            let status_msg = status_msg.clone();
            Column::new()
                .gap(6)
                .style(Style::new().min_height(0.0))
                .child(
                    TextInput::new(ssid_input.clone())
                        .placeholder("Network SSID...")
                        .style(
                            Style::new()
                                .height(28.0)
                                .padding(0, 10)
                                .background(theme.get().palette.surface_alt)
                                .border(1.0, theme.get().palette.border)
                                .radius(RADIUS_SM)
                                .color(theme.get().palette.text)
                                .font(type_body_small()),
                        ),
                )
                .child_when(
                    move || auth_mode.get() == "Enterprise",
                    move |_cx| {
                        Column::new()
                            .gap(6)
                            .child(
                                Row::new()
                                    .gap(6)
                                    .align(Align::Center)
                                    .style(Style::new().height(26.0))
                                    .child(
                                        Text::new("EAP").style(
                                            Style::new()
                                                .color(theme.get().palette.text_muted)
                                                .font(type_label_small())
                                                .width(72.0),
                                        ),
                                    )
                                    .child(selector_pill("PEAP", eap_method, "peap", theme))
                                    .child(selector_pill("TTLS", eap_method, "ttls", theme)),
                            )
                            .child(
                                Row::new()
                                    .gap(6)
                                    .align(Align::Center)
                                    .style(Style::new().height(26.0))
                                    .child(
                                        Text::new("Phase 2").style(
                                            Style::new()
                                                .color(theme.get().palette.text_muted)
                                                .font(type_label_small())
                                                .width(72.0),
                                        ),
                                    )
                                    .child(selector_pill("MSCHAPv2", phase2, "mschapv2", theme))
                                    .child(selector_pill("PAP", phase2, "pap", theme))
                                    .child(selector_pill("GTC", phase2, "gtc", theme)),
                            )
                            .child(labeled_input(
                                "Identity",
                                identity.clone(),
                                "Identity (e.g. user@domain)",
                                theme,
                            ))
                            .child(labeled_password_row(
                                "Password",
                                eap_password.clone(),
                                "EAP password…",
                                show_eap_password.clone(),
                                theme,
                            ))
                            .child(labeled_input(
                                "CA certificate",
                                ca_cert.clone(),
                                "CA cert path (optional)",
                                theme,
                            ))
                    },
                )
                .child_when(
                    move || auth_mode.get() != "Enterprise",
                    move |_cx| {
                        Column::new().gap(6).child(labeled_password_row(
                            "Password",
                            password.clone(),
                            "Password…",
                            show_password.clone(),
                            theme,
                        ))
                    },
                )
                .child_when(
                    move || show_static_ip.get(),
                    move |_cx| {
                        Column::new()
                            .gap(6)
                            .child(
                                Row::new()
                                    .gap(6)
                                    .align(Align::Center)
                                    .style(Style::new().height(28.0))
                                    .child(
                                        Text::new("IP").style(
                                            Style::new()
                                                .color(theme.get().palette.text_muted)
                                                .font(type_label_small())
                                                .width(72.0),
                                        ),
                                    )
                                    .child(
                                        Button::new(Text::new(move || {
                                            if ipv4_manual.get() { "Manual" } else { "DHCP" }
                                                .to_string()
                                        }))
                                        .style(move || {
                                            Style::new()
                                                .height(24.0)
                                                .padding(0, 8)
                                                .radius(RADIUS_SM)
                                                .background(if ipv4_manual.get() {
                                                    theme.get().palette.accent
                                                } else {
                                                    theme.get().palette.surface_alt
                                                })
                                                .border(
                                                    1.0,
                                                    if ipv4_manual.get() {
                                                        theme.get().palette.accent
                                                    } else {
                                                        theme.get().palette.border
                                                    },
                                                )
                                                .color(if ipv4_manual.get() {
                                                    theme.get().on_accent()
                                                } else {
                                                    theme.get().palette.text
                                                })
                                        })
                                        .cursor(CursorShape::Pointer)
                                        .on_click(move |_cx| ipv4_manual.update(|v| *v = !*v)),
                                    ),
                            )
                            .child(labeled_input(
                                "IPv4/CIDR",
                                ipv4_ip.clone(),
                                "192.168.1.50/24",
                                theme,
                            ))
                            .child(labeled_input(
                                "Gateway",
                                ipv4_gateway.clone(),
                                "192.168.1.1",
                                theme,
                            ))
                            .child(labeled_input(
                                "DNS",
                                ipv4_dns.clone(),
                                "1.1.1.1, 8.8.8.8",
                                theme,
                            ))
                    },
                )
                .child_when(
                    move || is_connected.get(),
                    move |_cx| {
                        Row::new()
                            .gap(8)
                            .align(Align::Center)
                            .style(Style::new().height(34.0))
                            .child(
                                Button::new(
                                    Text::new("Disconnect").style(
                                        Style::new()
                                            .color(theme.get().palette.danger)
                                            .font(type_label_small()),
                                    ),
                                )
                                .style(
                                    Style::new()
                                        .grow(1.0)
                                        .height(30.0)
                                        .radius(RADIUS_SM)
                                        .background(Color::rgba(
                                            theme.get().palette.danger.r,
                                            theme.get().palette.danger.g,
                                            theme.get().palette.danger.b,
                                            0x3B,
                                        ))
                                        .border(1.0, theme.get().palette.danger)
                                        .color(theme.get().palette.text),
                                )
                                .cursor(CursorShape::Pointer)
                                .on_click(disconnect.clone()),
                            )
                            .child(
                                Button::new(
                                    Text::new("Forget").style(
                                        Style::new()
                                            .color(theme.get().palette.danger)
                                            .font(type_label_small()),
                                    ),
                                )
                                .style(
                                    Style::new()
                                        .width(90.0)
                                        .height(30.0)
                                        .radius(RADIUS_SM)
                                        .background(Color::rgba(
                                            theme.get().palette.danger.r,
                                            theme.get().palette.danger.g,
                                            theme.get().palette.danger.b,
                                            0x3B,
                                        ))
                                        .border(1.0, theme.get().palette.danger)
                                        .color(theme.get().palette.text),
                                )
                                .cursor(CursorShape::Pointer)
                                .on_click(forget.clone()),
                            )
                    },
                )
                .child_when(
                    move || !status_msg.get().is_empty(),
                    move |_cx| {
                        Text::new(status_msg.get())
                            .style(
                                Style::new()
                                    .color(theme.get().palette.accent)
                                    .font(type_label_small()),
                            )
                            .elide(Elide::End)
                    },
                )
        }
    };
    // --- Network list (scrollable) -----------------------------------------
    let build_network_list = {
        let selected_ssid = selected_ssid.clone();
        let ssid_input = ssid_input.clone();
        let auth_mode = auth_mode.clone();
        move |_cx: &Cx| {
            Column::new()
                .gap(6)
                .style(Style::new().grow(1.0))
                .children_keyed(
                    move || wifi_networks.get(),
                    |n| n.ssid.clone(),
                    move |_cx, net| {
                        let n = net.get();
                        let ssid = n.ssid.clone();
                        let ssid2 = ssid.clone();
                        let secured = n.secured;
                        let enterprise = is_enterprise_security(n.security);
                        Button::new(
                            Row::new()
                                .gap(8)
                                .align(Align::Center)
                                .justify(Justify::SpaceBetween)
                                .style(Style::new().width(wifi_row_w))
                                .child(crate::ui::icon_text_fn(
                                    move || crate::icons::Icon::Settings,
                                    move || false,
                                    move || {
                                        if n.connected {
                                            theme.get().palette.accent
                                        } else {
                                            theme.get().palette.text
                                        }
                                    },
                                    16.0,
                                ))
                                .child(
                                    Text::new(ssid.clone()).elide(Elide::End).style(
                                        Style::new()
                                            .color(theme.get().palette.text)
                                            .font(type_title_small())
                                            .grow(1.0),
                                    ),
                                )
                                .child_when(
                                    move || secured,
                                    move |_cx| {
                                        crate::ui::icon_text_fn(
                                            move || crate::icons::Icon::Settings,
                                            move || false,
                                            move || theme.get().palette.text_muted,
                                            16.0,
                                        )
                                    },
                                )
                                .child(
                                    Text::new(format!("{}%", n.strength)).style(
                                        Style::new()
                                            .color(theme.get().palette.text_muted)
                                            .font(type_body_small())
                                            .width(32.0)
                                            .text_align(TextAlign::End),
                                    ),
                                )
                                .child(crate::ui::icon_text_fn(
                                    move || crate::icons::Icon::Settings,
                                    move || false,
                                    move || theme.get().palette.text_muted,
                                    16.0,
                                )),
                        )
                        .style(
                            Style::new()
                                .width(wifi_row_w)
                                .height(40.0)
                                .padding(0, 12)
                                .background(theme.get().surface_container_high())
                                .radius(RADIUS_MD)
                                .color(theme.get().palette.text),
                        )
                        .cursor(CursorShape::Pointer)
                        .on_click(move |_| {
                            selected_ssid.set(ssid2.clone());
                            ssid_input.set(ssid2.clone());
                            if enterprise {
                                auth_mode.update(|v| *v = "Enterprise".to_string());
                            } else {
                                auth_mode.update(|v| *v = "PSK / Simple".to_string());
                            }
                        })
                    },
                )
        }
    };

    // --- Current connection card -------------------------------------------
    let current_connection_card = {
        let active_title = active_title.clone();
        let active_detail = active_detail.clone();
        let active_device = active_device.clone();
        let disconnect_active = disconnect_active.clone();
        m3_card(theme)
            .style(Style::new().height(82.0))
            .gap(8)
            .child(
                Text::new("Current Connection").style(
                    Style::new()
                        .color(theme.get().palette.text)
                        .font(type_title_small()),
                ),
            )
            .child(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .justify(Justify::SpaceBetween)
                    .child(
                        Row::new()
                            .gap(8)
                            .align(Align::Center)
                            .child(
                                Text::new(move || active_title.get())
                                    .elide(Elide::End)
                                    .style(
                                        Style::new()
                                            .color(theme.get().palette.text)
                                            .font(type_title_small())
                                            .grow(1.0),
                                    ),
                            )
                            .child(
                                Text::new(move || active_detail.get()).style(
                                    Style::new()
                                        .color(theme.get().palette.text_muted)
                                        .font(type_label_small()),
                                ),
                            ),
                    )
                    .child_when(
                        move || active_device.get().is_some(),
                        move |_cx| {
                            let disconnect_active = disconnect_active.clone();
                            Button::new(crate::ui::icon_text_fn(
                                move || crate::icons::Icon::Settings,
                                move || false,
                                move || theme.get().palette.danger,
                                16.0,
                            ))
                            .style(
                                Style::new()
                                    .width(28.0)
                                    .height(28.0)
                                    .radius(RADIUS_SM)
                                    .background(Color::rgba(
                                        theme.get().palette.danger.r,
                                        theme.get().palette.danger.g,
                                        theme.get().palette.danger.b,
                                        0x3B,
                                    ))
                                    .border(1.0, theme.get().palette.danger)
                                    .color(theme.get().palette.text),
                            )
                            .cursor(CursorShape::Pointer)
                            .on_click(move |_cx| disconnect_active(_cx))
                        },
                    ),
            )
    };

    // --- Network auth & editor card ----------------------------------------
    let auth_editor_card = {
        let auth_mode = auth_mode.clone();
        let show_static_ip = show_static_ip.clone();
        let submit = submit.clone();
        let is_connecting = is_connecting.clone();
        let is_connected = is_connected.clone();
        let selected_ssid = selected_ssid.clone();
        let is_open = is_open.clone();
        let is_personal = is_personal.clone();
        m3_card(theme)
            .style(Style::new().grow(1.0).min_height(0.0))
            .padding(CARD_PADDING_COMPACT as u32, CARD_PADDING as u32)
            .gap(8)
            .child(
                Row::new()
                    .style(Style::new().height(26.0))
                    .gap(8)
                    .align(Align::Center)
                    .justify(Justify::SpaceBetween)
                    .child(
                        Text::new("Network Auth & Editor").style(
                            Style::new()
                                .color(theme.get().palette.text)
                                .font(type_title_small()),
                        ),
                    )
                    .child(
                        Row::new()
                            .gap(6)
                            .align(Align::Center)
                            .child(
                                Button::new(
                                    Text::new(move || {
                                        if auth_mode.get() == "Enterprise" {
                                            "Enterprise ▾".to_string()
                                        } else {
                                            "PSK / Simple".to_string()
                                        }
                                    })
                                    .style(move || {
                                        Style::new()
                                            .color(if auth_mode.get() == "Enterprise" {
                                                theme.get().palette.accent
                                            } else {
                                                theme.get().palette.text_muted
                                            })
                                            .font(type_label_small())
                                    }),
                                )
                                .style(
                                    Style::new()
                                        .background(theme.get().palette.surface_alt)
                                        .radius(RADIUS_SM)
                                        .padding(4, 8)
                                        .color(theme.get().palette.text),
                                )
                                .cursor(CursorShape::Pointer)
                                .on_click(move |_cx| {
                                    let next = if auth_mode.get() == "Enterprise" {
                                        "PSK / Simple"
                                    } else {
                                        "Enterprise"
                                    };
                                    auth_mode.update(|v| *v = next.to_string());
                                }),
                            )
                            .child(
                                Button::new(crate::ui::icon_text_fn(
                                    move || crate::icons::Icon::Settings,
                                    move || false,
                                    move || theme.get().palette.text_muted,
                                    16.0,
                                ))
                                .style(
                                    Style::new()
                                        .width(24.0)
                                        .height(24.0)
                                        .radius(RADIUS_SM)
                                        .background(theme.get().surface_container_high())
                                        .color(theme.get().palette.text),
                                )
                                .cursor(CursorShape::Pointer)
                                .on_click(move |_cx| show_static_ip.update(|v| *v = !*v)),
                            ),
                    ),
            )
            .child(
                ScrollView::new(build_form_body())
                    .style(Style::new().grow(1.0).min_height(0.0).clip(true)),
            )
            .child(
                Button::new(
                    Text::new(move || {
                        if is_connecting.get() {
                            "Connecting…".to_string()
                        } else {
                            "Connect".to_string()
                        }
                    })
                    .style(
                        Style::new()
                            .color(theme.get().on_accent())
                            .font(type_label_small()),
                    ),
                )
                .style(
                    Style::new()
                        .align_self(Align::Stretch)
                        .height(40.0)
                        .radius(RADIUS_SM)
                        .background(theme.get().palette.accent)
                        .color(theme.get().on_accent()),
                )
                .cursor(CursorShape::Pointer)
                .enabled(move || {
                    !is_connecting.get()
                        && !is_connected.get()
                        && !selected_ssid.get().is_empty()
                        && (is_open.get() || is_personal.get() || auth_mode.get() == "Enterprise")
                })
                .on_click(move |_cx| submit(_cx)),
            )
    };

    // --- Wi-Fi card ---------------------------------------------------------
    let toggle_wifi_empty = toggle_wifi.clone();
    let toggle_wifi_card = toggle_wifi.clone();
    let build_wifi_empty_off = move |_cx: &Cx| {
        Column::new()
            .align(Align::Center)
            .justify(Justify::Center)
            .gap(8)
            .style(Style::new().grow(1.0))
            .child(
                Column::new()
                    .align(Align::Center)
                    .gap(8)
                    .child(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::Settings,
                        move || false,
                        move || theme.get().palette.text_muted,
                        32.0,
                    ))
                    .child(
                        Text::new("Wi-Fi is turned off").style(
                            Style::new()
                                .color(theme.get().palette.text)
                                .font(type_title_medium()),
                        ),
                    )
                    .child(
                        Button::new(
                            Text::new("Enable Wi-Fi").style(
                                Style::new()
                                    .color(theme.get().on_accent())
                                    .font(type_label_small()),
                            ),
                        )
                        .style(
                            Style::new()
                                .width(110.0)
                                .height(30.0)
                                .radius(RADIUS_SM)
                                .background(theme.get().palette.accent)
                                .color(theme.get().palette.text),
                        )
                        .cursor(CursorShape::Pointer)
                        .on_click(toggle_wifi_empty.clone()),
                    ),
            )
    };

    let build_wifi_empty_scan = {
        let scanning = scanning.clone();
        move |_cx: &Cx| {
            Column::new()
                .align(Align::Center)
                .justify(Justify::Center)
                .style(Style::new().grow(1.0))
                .child(
                    Text::new(if scanning.get() {
                        "Scanning…"
                    } else {
                        "No Wi-Fi networks found"
                    })
                    .style(
                        Style::new()
                            .color(theme.get().palette.text_muted)
                            .font(type_body_small()),
                    ),
                )
        }
    };

    let wifi_card = {
        let wifi_enabled = wifi_enabled.clone();
        let rescan = rescan.clone();
        m3_card(theme)
            .style(
                Style::new()
                    .grow(1.0)
                    .width(right_card_w)
                    .height(layout.content_height),
            )
            .gap(8)
            .child(
                Row::new()
                    .gap(8)
                    .align(Align::Center)
                    .justify(Justify::SpaceBetween)
                    .child(
                        Text::new("Wi-Fi").style(
                            Style::new()
                                .color(theme.get().palette.text)
                                .font(type_title_medium()),
                        ),
                    )
                    .child(
                        Row::new()
                            .gap(8)
                            .align(Align::Center)
                            .child(
                                Button::new(crate::ui::icon_text_fn(
                                    move || crate::icons::Icon::Settings,
                                    move || false,
                                    move || theme.get().palette.text_muted,
                                    16.0,
                                ))
                                .style(
                                    Style::new()
                                        .width(28.0)
                                        .height(28.0)
                                        .radius(RADIUS_SM)
                                        .background(theme.get().surface_container_high())
                                        .color(theme.get().palette.text),
                                )
                                .cursor(CursorShape::Pointer)
                                .on_click(rescan.clone()),
                            )
                            .child(
                                Button::new(
                                    Column::new()
                                        .gap(0)
                                        .style(Style::new().width(44.0).height(24.0))
                                        .child_when(
                                            move || !wifi_enabled.get(),
                                            move |_cx| {
                                                Row::new()
                                                    .gap(0)
                                                    .align(Align::Center)
                                                    .style(Style::new().width(44.0).height(24.0))
                                                    .child(
                                                        Row::new().style(
                                                            Style::new()
                                                                .width(18.0)
                                                                .height(18.0)
                                                                .radius(9.0)
                                                                .background(
                                                                    theme.get().on_accent(),
                                                                ),
                                                        ),
                                                    )
                                                    .child(
                                                        Spacer::new().style(Style::new().grow(1.0)),
                                                    )
                                            },
                                        )
                                        .child_when(
                                            move || wifi_enabled.get(),
                                            move |_cx| {
                                                Row::new()
                                                    .gap(0)
                                                    .align(Align::Center)
                                                    .style(Style::new().width(44.0).height(24.0))
                                                    .child(
                                                        Spacer::new().style(Style::new().grow(1.0)),
                                                    )
                                                    .child(
                                                        Row::new().style(
                                                            Style::new()
                                                                .width(18.0)
                                                                .height(18.0)
                                                                .radius(9.0)
                                                                .background(
                                                                    theme.get().on_accent(),
                                                                ),
                                                        ),
                                                    )
                                            },
                                        ),
                                )
                                .style(move || {
                                    Style::new()
                                        .width(44.0)
                                        .height(24.0)
                                        .radius(RADIUS_PILL)
                                        .background(if wifi_enabled.get() {
                                            theme.get().palette.accent
                                        } else {
                                            theme.get().palette.border
                                        })
                                        .color(theme.get().palette.text)
                                })
                                .cursor(CursorShape::Pointer)
                                .on_click(toggle_wifi_card.clone()),
                            ),
                    ),
            )
            .child_when(
                move || wifi_enabled.get() && !wifi_networks.get().is_empty(),
                move |_cx| {
                    Row::new()
                        .style(
                            Style::new()
                                .background(theme.get().palette.surface_alt)
                                .radius(RADIUS_SM)
                                .padding(2, 8),
                        )
                        .child(
                            Text::new("Available").style(
                                Style::new()
                                    .color(theme.get().palette.text_muted)
                                    .font(type_label_small()),
                            ),
                        )
                },
            )
            .child_when(
                move || wifi_enabled.get() && !wifi_networks.get().is_empty(),
                move |_cx| {
                    Row::new().style(
                        Style::new()
                            .height(1.0)
                            .background(theme.get().palette.border.with_alpha(0.25)),
                    )
                },
            )
            .child_when(
                move || wifi_enabled.get() && !wifi_networks.get().is_empty(),
                move |_cx| {
                    ScrollView::new(build_network_list(_cx))
                        .style(Style::new().grow(1.0).clip(true))
                },
            )
            .child_when(
                move || !wifi_enabled.get(),
                move |_cx| build_wifi_empty_off(_cx),
            )
            .child_when(
                move || wifi_enabled.get() && wifi_networks.get().is_empty(),
                move |_cx| build_wifi_empty_scan(_cx),
            )
    };

    // --- Layout -----------------------------------------------------------
    let left_column = Column::new()
        .style(
            Style::new()
                .width(LEFT_CARD_W)
                .height(layout.content_height),
        )
        .gap(PANE_GAP as u32)
        .child(current_connection_card)
        .child(auth_editor_card);

    Column::new()
        .align(Align::Center)
        .style(
            Style::new()
                .width(layout.content_width)
                .height(layout.content_height)
                .color(theme.get().palette.text),
        )
        .child(
            Row::new()
                .gap(PANE_GAP as u32)
                .align(Align::Stretch)
                .style(
                    Style::new()
                        .width(layout.content_width)
                        .height(layout.content_height),
                )
                .child(left_column)
                .child(wifi_card),
        )
}
// Helpers -----------------------------------------------------------------

fn labeled_input(
    label: &'static str,
    value: Signal<String>,
    placeholder: &'static str,
    theme: Memo<Theme>,
) -> Row {
    Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().height(28.0))
        .child(
            Text::new(label).style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_label_small())
                    .width(86.0),
            ),
        )
        .child(
            TextInput::new(value).placeholder(placeholder).style(
                Style::new()
                    .grow(1.0)
                    .height(28.0)
                    .padding(0, 10)
                    .background(theme.get().palette.surface_alt)
                    .border(1.0, theme.get().palette.border)
                    .radius(RADIUS_SM)
                    .color(theme.get().palette.text)
                    .font(type_body_small()),
            ),
        )
}

fn labeled_password_row(
    label: &'static str,
    value: Signal<String>,
    placeholder: &'static str,
    show: Signal<bool>,
    theme: Memo<Theme>,
) -> Row {
    let toggle = show.clone();
    Row::new()
        .gap(8)
        .align(Align::Center)
        .style(Style::new().height(28.0))
        .child(
            Text::new(label).style(
                Style::new()
                    .color(theme.get().palette.text_muted)
                    .font(type_label_small())
                    .width(86.0),
            ),
        )
        .child(
            TextInput::new(value)
                .placeholder(placeholder)
                .password(move || !show.get())
                .style(
                    Style::new()
                        .grow(1.0)
                        .height(28.0)
                        .padding(0, 10)
                        .background(theme.get().palette.surface_alt)
                        .border(1.0, theme.get().palette.border)
                        .radius(RADIUS_SM)
                        .color(theme.get().palette.text)
                        .font(type_body_small()),
                ),
        )
        .child(
            Button::new(
                Text::new(move || {
                    if show.get() {
                        Icon::VisibilityOff.glyph().to_string()
                    } else {
                        Icon::Visibility.glyph().to_string()
                    }
                })
                .style(
                    Style::new()
                        .font(icon(11.0))
                        .color(theme.get().palette.text),
                ),
            )
            .style(
                Style::new()
                    .width(28.0)
                    .height(28.0)
                    .background(theme.get().surface_container_high())
                    .radius(RADIUS_SM)
                    .color(theme.get().palette.text),
            )
            .cursor(CursorShape::Pointer)
            .on_click(move |_cx| toggle.update(|v| *v = !*v)),
        )
}

fn selector_pill(
    label: &'static str,
    value: Signal<String>,
    current: &'static str,
    theme: Memo<Theme>,
) -> Button {
    let check = value.clone();
    let set = value.clone();
    Button::new(Text::new(label))
        .style(move || {
            let active = check.get() == current;
            Style::new()
                .height(24.0)
                .padding(0, 8)
                .radius(RADIUS_SM)
                .background(if active {
                    theme.get().palette.accent
                } else {
                    theme.get().palette.surface_alt
                })
                .border(
                    1.0,
                    if active {
                        theme.get().palette.accent
                    } else {
                        theme.get().palette.border
                    },
                )
                .color(if active {
                    theme.get().on_accent()
                } else {
                    theme.get().palette.text
                })
        })
        .cursor(CursorShape::Pointer)
        .on_click(move |_cx| set.set(current.to_string()))
}

fn is_enterprise_security(security: WifiSecurity) -> bool {
    matches!(
        security,
        WifiSecurity::WpaEap | WifiSecurity::Wpa2Eap | WifiSecurity::Wpa3SuiteB192
    )
}
