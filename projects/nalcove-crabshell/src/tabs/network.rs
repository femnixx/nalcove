//! Tab 14 — Network / Wi-Fi. Radio toggle, current connection, nearby
//! SSIDs, PSK / Enterprise (802.1X) connect and saved-profile editor.
//! Ported from `ConnectTab.qml` using NetworkManager over D-Bus via
//! crabshell-services. All D-Bus calls are already asynchronous off the
//! UI thread.

use crabshell::prelude::*;
use crate::theme::*;

pub fn network_tab(cx: &Cx) -> Column {
	let network = cx.network();
	let devices = network.devices();
	let wifi_networks = network.wifi_networks();
	let saved_connections = network.saved_connections();

	// --- Single source of truth: Wi-Fi radio state -----------------------
	let wifi_enabled = network.wifi_enabled();

	// --- UI state ---------------------------------------------------------
	let scanning = cx.signal(false);
	let selected_ssid = cx.signal(String::new());
	let password = cx.signal(String::new());
	let show_password = cx.signal(false);
	let status_msg = cx.signal(String::new());

	// Enterprise (802.1X) profile fields.
	let eap_method = cx.signal("peap".to_string());
	let phase2 = cx.signal("mschapv2".to_string());
	let identity = cx.signal(String::new());
	let anonymous_identity = cx.signal(String::new());
	let eap_password = cx.signal(String::new());
	let show_eap_password = cx.signal(false);
	let ca_cert = cx.signal(String::new());
	let no_ca_cert = cx.signal(true);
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

	let device_path = cx.memo(move || {
		wifi_device.with(|d| d.as_ref().map(|d| d.path.clone()).unwrap_or_default())
	});

	let selected_network = cx.memo(move || {
		let sel = selected_ssid.get();
		if sel.is_empty() {
			None
		} else {
			wifi_networks.get().iter().find(|n| n.ssid == sel).cloned()
		}
	});

	let is_connected = cx.memo(move || {
		selected_network.with(|n| n.as_ref().map_or(false, |n| n.connected))
	});

	let is_saved = cx.memo(move || {
		let sel = selected_ssid.get();
		if sel.is_empty() {
			false
		} else {
			saved_connections
				.get()
				.iter()
				.any(|c| c.ssid.as_deref() == Some(&sel))
		}
	});

	let security = cx.memo(move || {
		selected_network.with(|n| n.as_ref().map(|n| n.security).unwrap_or(WifiSecurity::Unknown))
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

	let is_enterprise = cx.memo(move || {
		matches!(
			security.get(),
			WifiSecurity::WpaEap | WifiSecurity::Wpa2Eap | WifiSecurity::Wpa3SuiteB192
		)
	});

	let security_label = cx.memo(move || {
		match security.get() {
			WifiSecurity::Open => "Open".to_string(),
			WifiSecurity::Owe => "Enhanced Open".to_string(),
			WifiSecurity::Wep => "WEP".to_string(),
			WifiSecurity::WpaPsk | WifiSecurity::Wpa2Psk | WifiSecurity::Sae => {
				"WPA-Personal".to_string()
			}
			WifiSecurity::WpaEap | WifiSecurity::Wpa2Eap | WifiSecurity::Wpa3SuiteB192 => {
				"WPA-Enterprise".to_string()
			}
			WifiSecurity::Unknown => "Unknown".to_string(),
			_ => "Unknown".to_string(),
		}
	});

	let active_network = cx.memo(move || {
		wifi_networks.get().iter().find(|n| n.connected).cloned()
	});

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

	let device_ip = cx.memo(move || {
		wifi_device.with(|d| d.as_ref().map(|d| d.ipv4_address.clone()).unwrap_or_default())
	});

	let active_signal = cx.memo(move || {
		active_network.with(|n| n.as_ref().map(|n| n.strength).unwrap_or(0))
	});

	let is_connecting = cx.memo(move || {
		wifi_device.with(|d| d.as_ref().map_or(false, |d| d.state == NetworkState::Connecting))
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
		let no_ca_cert = no_ca_cert.clone();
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
		let is_open = is_open.clone();
		let is_enterprise = is_enterprise.clone();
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
			settings.insert("connection".to_string(), serde_json::Value::Object(connection));

			let mut wireless = serde_json::Map::new();
			wireless.insert("ssid".to_string(), serde_json::Value::String(ssid.clone()));
			wireless.insert("mode".to_string(), serde_json::Value::String("infrastructure".to_string()));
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
			} else if is_enterprise.get() {
				let mut sec = serde_json::Map::new();
				sec.insert("key-mgmt".to_string(), serde_json::Value::String("wpa-eap".to_string()));
				let mut eap = serde_json::Map::new();
				eap.insert("eap".to_string(), serde_json::Value::String(eap_method.get()));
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
				if no_ca_cert.get() {
					eap.insert(
						"system-ca-certs".to_string(),
						serde_json::Value::Bool(true),
					);
				} else if !ca_cert.get().is_empty() {
					eap.insert(
						"ca-cert".to_string(),
						serde_json::Value::String(ca_cert.get()),
					);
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
				ipv4.insert("method".to_string(), serde_json::Value::String("manual".to_string()));
				let mut addr = serde_json::Map::new();
				if !ipv4_ip.get().is_empty() {
					addr.insert("address".to_string(), serde_json::Value::String(ipv4_ip.get()));
				}
				if !ipv4_gateway.get().is_empty() {
					addr.insert("gateway".to_string(), serde_json::Value::String(ipv4_gateway.get()));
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
				ipv4.insert("method".to_string(), serde_json::Value::String("auto".to_string()));
			}
			settings.insert("ipv4".to_string(), serde_json::Value::Object(ipv4));

			let value = serde_json::Value::Object(settings);
			network.add_connection(&value);
			status_msg.set(format!("Saved profile for {ssid}"));
		}
	};

	let submit_password = {
		let connect = connect.clone();
		let save_profile = save_profile.clone();
		let is_enterprise = is_enterprise.clone();
		move |_cx: &Cx, _text: &str| {
			if is_enterprise.get() {
				save_profile(_cx);
			} else {
				connect(_cx);
			}
		}
	};

	let style_card = || {
		Style::new()
			.width(EXPANDED_W / 2.0 - 24.0)
			.background(CARD_BG)
			.border(1.0, CARD_BORDER)
			.radius(RADIUS_LG)
	};

	let style_pill = move |active: bool| {
		Style::new()
			.background(if active { ACCENT } else { CARD_LIFT })
			.border(1.0, if active { ACCENT } else { CARD_BORDER })
			.radius(RADIUS_SM)
			.color(if active { Color::hex("#050505") } else { TEXT })
	};

	// --- Header: interactive Wi-Fi toggle ---------------------------------
	let wifi_header = {
		let on = wifi_enabled.clone();
		Row::new()
			.gap(PANE_GAP as u32)
			.align(Align::Center)
			.style(Style::new().height(24.0))
			.child(
				Button::new(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.child(
							Text::glyph(move || {
								if on.get() {
									"\u{f023}".to_string()
								} else {
									"\u{f00d}".to_string()
								}
							})
							.style(Style::new().font(icon(12.0))),
						)
						.child(
							Text::new(move || {
								if on.get() {
									"Wi-Fi On".to_string()
								} else {
									"Wi-Fi Off".to_string()
								}
							})
							.style(Style::new().color(TEXT).font(type_title_small())),
						),
				)
				.style(move || style_pill(on.get()))
				.cursor(CursorShape::Pointer)
				.on_click(toggle_wifi.clone()),
			)
			.child(Spacer::new().style(Style::new().grow(1.0)))
	};

	// --- Status card ------------------------------------------------------
	let status_card = {
		let current_connection = current_connection.clone();
		let security_label = security_label.clone();
		let active_signal = active_signal.clone();
		let device_ip = device_ip.clone();
		let is_connected = is_connected.clone();
		let network = network.clone();
		let network2 = network.clone();
		let device_path = device_path.clone();
		let selected_ssid = selected_ssid.clone();
		let status_msg = status_msg.clone();
		let wifi_enabled = wifi_enabled.clone();

		Column::new()
			.gap(PANE_GAP as u32)
			.child(
				Row::new()
					.gap(8)
					.align(Align::Center)
					.style(Style::new().height(64.0))
					.child(
						Column::new()
							.align(Align::Center)
							.justify(Justify::Center)
							.style(Style::new().width(28.0).height(28.0).radius(RADIUS_SM).background(CARD_LIFT).border(1.0, CARD_BORDER))
							.child(
								Text::glyph(move || {
									if is_connected.get() {
										"\u{f1eb}".to_string()
									} else {
										"\u{f012}".to_string()
									}
								})
								.style(Style::new().font(icon(14.0)).color(ACCENT)),
							),
					)
					.child(
						Column::new()
							.gap(2)
							.style(Style::new().grow(1.0))
							.child(
								Text::new(move || {
									current_connection
										.get()
										.clone()
										.unwrap_or_else(|| "Not connected".to_string())
								})
								.style(Style::new().color(TEXT).font(type_title_medium()))
								.elide(Elide::End),
							)
							.child(
								Text::new(move || {
									if is_connected.get() {
										format!(
											"{} • {}% • {}",
											security_label.get(),
											active_signal.get(),
											device_ip.get()
										)
									} else {
										wifi_device.with(|d| {
											d.as_ref().map_or("Wi-Fi radio".to_string(), |d| match d.state {
												NetworkState::Connected => "Connected".to_string(),
												NetworkState::Connecting => "Connecting…".to_string(),
												_ => "Disconnected".to_string(),
											})
										})
									}
								})
								.style(Style::new().color(TEXT_MUTED).font(type_label_small())),
							),
					)
					.child(Spacer::new().style(Style::new().grow(1.0)))
					.child(
						Button::new(
							Text::glyph(move || {
								if is_connected.get() {
									"\u{f012}".to_string()
								} else {
									"\u{f023}".to_string()
								}
							})
							.style(Style::new().font(icon(14.0)).color(ACCENT)),
						)
						.style(Style::new().width(28.0).height(26.0).radius(RADIUS_SM).background(CARD_LIFT).border(1.0, CARD_BORDER))
						.cursor(CursorShape::Pointer)
						.on_click(move |_cx| {
							if is_connected.get() {
								let dev = device_path.get();
								if !dev.is_empty() {
									network2.disconnect(&dev);
								}
								let ssid = selected_ssid.get();
								if !ssid.is_empty() {
									status_msg.set(format!("Disconnected from {ssid}"));
								}
								selected_ssid.set(String::new());
							} else {
								network2.set_wifi_enabled(!wifi_enabled.get());
							}
						}),
					),
			)
			.child_when(
				move || is_connected.get(),
				move |_cx| {
		let network = network.clone();
		let device_path = device_path.clone();
					let selected_ssid = selected_ssid.clone();
					let status_msg = status_msg.clone();
					Row::new()
						.gap(8)
						.align(Align::Center)
						.style(Style::new().height(34.0).radius(RADIUS_MD).background(Color::hex("#151519")).border(1.0, Color::hex("#2C2C33")))
						.child(
							Button::new(Text::glyph("\u{f127}").style(Style::new().font(icon(11.0)).color(Color::hex("#FCA5A5"))))
								.style(Style::new().width(28.0).height(26.0).radius(RADIUS_SM).background(Color::hex("#4A252B")).border(1.0, Color::hex("#F87171")))
								.cursor(CursorShape::Pointer)
								.on_click(move |_cx| {
									let dev = device_path.get();
									if !dev.is_empty() {
										network.disconnect(&dev);
									}
									let ssid = selected_ssid.get();
									if !ssid.is_empty() {
										status_msg.set(format!("Disconnected from {ssid}"));
									}
									selected_ssid.set(String::new());
								}),
						)
						.child(
							Text::new("Disconnect").style(Style::new().color(TEXT_MUTED).font(type_label_small())),
						)
				},
			)
	};

	// --- Editor card (selection-driven) -----------------------------------
	let build_editor_empty = move |_cx: &Cx| {
		Column::new()
			.align(Align::Center)
			.justify(Justify::Center)
			.gap(8)
			.style(Style::new().width(EXPANDED_W / 2.0 - 24.0).height(220.0))
			.child(
				Text::new("Select a network to connect or edit its profile")
					.style(Style::new().color(TEXT_MUTED).font(type_body_medium())),
			)
	};

	let build_editor_content = {
		let password = password.clone();
		let show_password = show_password.clone();
		let submit_password = submit_password.clone();
		let identity = identity.clone();
		let anonymous_identity = anonymous_identity.clone();
		let eap_password = eap_password.clone();
		let show_eap_password = show_eap_password.clone();
		let no_ca_cert = no_ca_cert.clone();
		let domain_suffix = domain_suffix.clone();
		let eap_method = eap_method.clone();
		let phase2 = phase2.clone();
		move |_cx: &Cx| {
			// Password field with visibility toggle.
			let password_row = Row::new()
				.gap(8)
				.align(Align::Center)
				.style(Style::new().height(34.0))
				.child(
					TextInput::new(password.clone())
						.placeholder("Password…")
						.password(move || !show_password.get())
						.on_accept(submit_password.clone())
						.style(Style::new().grow(1.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM)),
				)
				.child(
					Button::new(Text::glyph(if show_password.get() { "\u{f070}" } else { "\u{f06e}" }))
						.style(Style::new().width(34.0).height(34.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM))
						.cursor(CursorShape::Pointer)
						.on_click(move |_cx| {
							let show_password = show_password.clone();
							show_password.set(!show_password.get());
						}),
				);
			// Scrollable editor body.
			let body = Column::new().gap(PANE_GAP as u32)
				.child(password_row)
				.child(
					Row::new()
						.gap(8)
						.align(Align::Center)
						.style(Style::new().height(24.0))
						.child(
							Text::new(move || {
								let net = selected_network.get();
								match net {
									Some(n) => format!("Connect to \"{}\"", n.ssid),
									None => "Connect to network".to_string(),
								}
							})
							.style(Style::new().color(TEXT).font(type_title_small()))
							.style(Style::new().grow(1.0)),
					),
				)
				.child(
					Text::new(move || security_label.get())
						.style(Style::new().color(ACCENT).font(type_label_small())),
				)
				.child_when(
					move || !selected_ssid.get().is_empty() && is_saved.get(),
					move |_cx| {
						Text::new("Saved network").style(Style::new().color(TEXT_MUTED).font(type_label_small()))
					},
				)
		// Enterprise (802.1X) fields.
		.child_when(
			move || is_enterprise.get(),
			move |_cx| {
				let eap_method = eap_method.clone();
				let phase2 = phase2.clone();
				let eap_password = eap_password.clone();
				let show_eap_password = show_eap_password.clone();
				Column::new().gap(PANE_GAP as u32)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.style(Style::new().height(34.0))
							.child(
								Text::new("EAP method")
									.style(Style::new().color(TEXT_MUTED).font(type_label_small()))
									.style(Style::new().width(86.0)),
							)
							.child(
								Button::new(Text::new(eap_method.get()))
									.style(Style::new().grow(1.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM))
									.cursor(CursorShape::Pointer)
									.on_click(move |_cx| {
										let eap_method = eap_method.clone();
										let next = match eap_method.get().as_str() {
											"peap" => "ttls",
											"ttls" => "tls",
											"tls" => "pwd",
											_ => "peap",
										};
										eap_method.set(next.to_string());
									}),
							),
					)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.style(Style::new().height(34.0))
							.child(
								Text::new("Phase 2")
									.style(Style::new().color(TEXT_MUTED).font(type_label_small()))
									.style(Style::new().width(86.0)),
							)
							.child(
								Button::new(Text::new(phase2.get()))
									.style(Style::new().grow(1.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM))
									.cursor(CursorShape::Pointer)
									.on_click(move |_cx| {
										let phase2 = phase2.clone();
										let next = match phase2.get().as_str() {
											"mschapv2" => "pap",
											"pap" => "gtc",
											"gtc" => "mschap",
											_ => "mschapv2",
										};
										phase2.set(next.to_string());
									}),
							)
							.visible(move || eap_method.get() == "peap" || eap_method.get() == "ttls"),
					)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.style(Style::new().height(34.0))
							.child(
								Text::new("Identity")
									.style(Style::new().color(TEXT_MUTED).font(type_label_small()))
									.style(Style::new().width(86.0)),
							)
							.child(
								TextInput::new(identity.clone())
									.placeholder("user@domain")
									
									.style(Style::new().grow(1.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM)),
							),
					)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.style(Style::new().height(34.0))
							.child(
								Text::new("Anonymous identity")
									.style(Style::new().color(TEXT_MUTED).font(type_label_small()))
									.style(Style::new().width(86.0)),
							)
							.child(
								TextInput::new(anonymous_identity.clone())
									.placeholder("anonymous@domain")
									
									.style(Style::new().grow(1.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM)),
							),
					)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.style(Style::new().height(34.0))
							.child(
								Text::new("EAP password")
									.style(Style::new().color(TEXT_MUTED).font(type_label_small()))
									.style(Style::new().width(86.0)),
							)
							.child(
								TextInput::new(eap_password.clone())
									.placeholder("EAP password…")
									.password(move || !show_eap_password.get())
									
									.style(Style::new().grow(1.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM)),
							),
					)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.style(Style::new().height(34.0))
							.child(
								Text::new("CA certificate")
									.style(Style::new().color(TEXT_MUTED).font(type_label_small()))
									.style(Style::new().width(86.0)),
							)
							.child(
								Button::new(Text::new(if no_ca_cert.get() { "No CA" } else { "Browse" }))
									.style(Style::new().grow(1.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM))
									.cursor(CursorShape::Pointer)
									.on_click(move |_cx| {
										let no_ca_cert = no_ca_cert.clone();
										no_ca_cert.set(!no_ca_cert.get());
									}),
							),
					)
					.child(
						Row::new()
							.gap(8)
							.align(Align::Center)
							.style(Style::new().height(34.0))
							.child(
								Text::new("Domain suffix")
									.style(Style::new().color(TEXT_MUTED).font(type_label_small()))
									.style(Style::new().width(86.0)),
							)
							.child(
								TextInput::new(domain_suffix.clone())
									.placeholder("example.edu")
									
									.style(Style::new().grow(1.0).background(INPUT_BG).border(1.0, INPUT_BORDER).radius(RADIUS_SM)),
							),
					)
					// Bottom padding so the last field is never clipped behind the action bar.
					.child(Spacer::new().style(Style::new().height(64.0)))
			},
		);

			// Action bar.
			let action_bar = {
				let connect = connect.clone();
				let disconnect = disconnect.clone();
				let forget = forget.clone();
				let forget_connected = forget.clone();
				let save_profile = save_profile.clone();
				let is_connected = is_connected.clone();
				let is_open = is_open.clone();
				let is_enterprise = is_enterprise.clone();
				let is_personal = is_personal.clone();
				let is_connecting = is_connecting.clone();
				let selected_ssid = selected_ssid.clone();
				Row::new()
					.gap(8)
					.align(Align::Center)
					.style(Style::new().height(38.0))
					.child_when(
						move || !is_connected.get(),
						move |_cx| {
							let forget = forget.clone();
							let save_profile = save_profile.clone();
							let connect = connect.clone();
							Column::new().gap(8)
								.child(
									Button::new(
										Text::new(move || {
											if is_connecting.get() {
												"Connecting…".to_string()
											} else {
												"Connect".to_string()
											}
										})
										.style(Style::new().color(Color::hex("#050505")).font(type_label_small())),
									)
									.style(Style::new().grow(1.0).height(30.0).radius(RADIUS_SM).background(ACCENT))
									.cursor(CursorShape::Pointer)
									.enabled(move || {
										!is_connecting.get()
											&& !selected_ssid.get().is_empty()
											&& (is_open.get() || is_personal.get() || is_enterprise.get())
									})
									.on_click(move |_cx| {
										if is_enterprise.get() {
											save_profile(_cx);
										} else {
											connect(_cx);
										}
									}),
								)
								.child_when(
									move || is_saved.get(),
									move |_cx| {
										let forget = forget.clone();
										Column::new().gap(8)
											.child(
												Button::new(Text::new("Edit Password").style(Style::new().color(TEXT).font(type_label_small())))
													.style(Style::new().width(110.0).height(30.0).radius(RADIUS_SM).background(CARD_LIFT).border(1.0, CARD_BORDER))
													.cursor(CursorShape::Pointer)
													.on_click(move |_cx| {}),
											)
											.child(
												Button::new(Text::new("Forget").style(Style::new().color(Color::hex("#F87171")).font(type_label_small())))
													.style(Style::new().width(90.0).height(30.0).radius(RADIUS_SM).background(Color::hex("#2A161B")).border(1.0, Color::hex("#F87171")))
													.cursor(CursorShape::Pointer)
													.on_click(forget.clone()),
											)
									},
								)
						},
					)
					.child_when(
						move || is_connected.get(),
						move |_cx| {
							let disconnect = disconnect.clone();
							let forget_connected = forget_connected.clone();
							Column::new().gap(8)
								.child(
									Button::new(Text::new("Disconnect").style(Style::new().color(Color::hex("#FCA5A5")).font(type_label_small())))
										.style(Style::new().grow(1.0).height(30.0).radius(RADIUS_SM).background(Color::hex("#4A252B")).border(1.0, Color::hex("#F87171")))
										.cursor(CursorShape::Pointer)
										.on_click(disconnect.clone()),
								)
								.child(
									Button::new(Text::new("Forget").style(Style::new().color(Color::hex("#F87171")).font(type_label_small())))
										.style(Style::new().width(90.0).height(30.0).radius(RADIUS_SM).background(Color::hex("#2A161B")).border(1.0, Color::hex("#F87171")))
										.cursor(CursorShape::Pointer)
										.on_click(forget_connected.clone()),
								)
						},
					)
			};

			Column::new()
				.gap(PANE_GAP as u32)
				.child(body)
				.child(action_bar)
		}
	};
	// --- Network list (scrollable, space-between rows) --------------------
	let build_network_list = {
		let selected_ssid = selected_ssid.clone();
		let saved_connections = saved_connections.clone();
		move |_cx: &Cx| {
			Column::new()
				.gap(8)
				.style(Style::new().grow(1.0))
				.children_keyed(
					move || wifi_networks.get(),
					|n| n.ssid.clone(),
					move |_cx, net| {
						let n = net.get();
						let ssid = n.ssid.clone();
						let chosen = selected_ssid.get() == ssid;
						let in_use = n.connected;
						let security = n.security;
						let signal = n.strength;
						let ssid2 = ssid.clone();
						let ssid_saved = saved_connections.with(|s| s.iter().any(|c| c.ssid.as_deref() == Some(&ssid)));

						let badge: Option<(&'static str, Color)> = if in_use {
							Some(("Connected", ACCENT))
						} else if ssid_saved {
							Some(("Saved", CHIP_ACTIVE_BORDER))
						} else if is_enterprise_security(security) {
							Some(("802.1X", TEXT_MUTED))
						} else {
							None
						};

						Button::new(
							Row::new()
								.gap(PANE_GAP as u32)
								.align(Align::Center)
								.style(Style::new().height(40.0).padding(0, CARD_PADDING_COMPACT as u32))
								// Left group: signal icon + SSID (+ badge).
								.child(
									Row::new().gap(8).align(Align::Center)
										.child(
											Text::glyph(security_icon(security))
												.style(Style::new().font(icon(12.0)).color(if in_use { ACCENT } else { TEXT })),
										)
										.child(
											Text::new(ssid.clone()).elide(Elide::End).style(Style::new().color(TEXT).font(type_title_small())).style(Style::new().grow(1.0)),
										)
										.child_when(
											move || badge.is_some(),
											move |_cx| {
												let (label, color) = badge.unwrap();
												Text::new(label)
													.style(Style::new().color(color).font(type_label_small()))
													.style(Style::new().padding(1, 6).background(Color::hex("#1D1D24")).border(1.0, color).radius(RADIUS_XS))
											},
										),
								)
								// Spacer pushes the right group to the far edge.
								.child(Spacer::new().style(Style::new().grow(1.0)))
								// Right group: lock + signal + arrow.
								.child_when(
									move || !matches!(security, WifiSecurity::Open | WifiSecurity::Owe | WifiSecurity::Unknown),
									move |_cx| {
										Text::glyph("\u{f023}").style(Style::new().font(icon(10.0)).color(TEXT_MUTED))
									},
								)
								.child(
									Text::new(format!("{signal}%")).style(Style::new().color(TEXT_DIM).font(type_body_small())).style(Style::new().width(32.0)),
								)
								.child(
									Text::new("\u{f061}").style(Style::new().font(icon(10.0)).color(TEXT_MUTED)),
								),
						)
						.style(move || {
							let bg = if in_use {
								"#211C30".to_string()
							} else if chosen {
								"#1C1B26".to_string()
							} else {
								"#141418".to_string()
							};
							let border = if in_use || chosen { ACCENT } else { Color::hex("#222228") };
							Style::new().background(Color::hex(&bg)).border(1.0, border).radius(RADIUS_MD)
						})
						.cursor(CursorShape::Pointer)
						.on_click(move |_| {
							selected_ssid.set(ssid2.clone());
						})
					},
				)
		}
	};

	// --- Right header -----------------------------------------------------
	let right_header = {
		let scanning = scanning.clone();
		let wifi_enabled = wifi_enabled.clone();
		let rescan = rescan.clone();
		Row::new()
			.gap(PANE_GAP as u32)
			.align(Align::Center)
			.style(Style::new().height(24.0))
			.child(
				Text::new("Wi-Fi Networks").style(Style::new().color(TEXT).font(type_title_medium())),
			)
			.child_when(
				move || wifi_enabled.get(),
				move |_cx| {
					Column::new().gap(2)
						.child(
							Row::new().gap(8).align(Align::Center)
								.child_when(
									move || scanning.get(),
									move |_cx| {
										Text::new("Scanning…").style(Style::new().color(ACCENT).font(type_label_small()))
									},
								)
								.child(
									Button::new(Text::glyph("\u{f002}").style(Style::new().font(icon(11.0)).color(ACCENT)))
										.style(Style::new().width(22.0).height(22.0).radius(RADIUS_XS).background(CARD_LIFT).border(1.0, CARD_BORDER))
										.cursor(CursorShape::Pointer)
										.on_click(rescan.clone()),
								)
						)
					},
			)
			.child(Spacer::new().style(Style::new().grow(1.0)))
	};

	let subtitle = cx.memo(move || {
		if wifi_enabled.get() {
			let count = wifi_networks.get().len();
			if count == 0 {
				"No networks found".to_string()
			} else {
				format!("{count} networks")
			}
		} else {
			"Wi-Fi is turned off".to_string()
		}
	});

	// --- Empty state (right, shown when Wi-Fi off) ------------------------
	let build_empty_state = move |_cx: &Cx| {
		Column::new()
			.align(Align::Center)
			.justify(Justify::Center)
			.gap(8)
			.style(Style::new().grow(1.0))
			.child(
				Column::new().align(Align::Center).gap(8)
					.child(Text::glyph("\u{f00d}").style(Style::new().font(icon(32.0)).color(TEXT_DIM)))
					.child(Text::new("Wi-Fi is turned off").style(Style::new().color(TEXT).font(type_title_medium())))
					.child(
						Button::new(Text::new("Enable Wi-Fi").style(Style::new().color(Color::hex("#050505")).font(type_label_small())))
							.style(Style::new().width(110.0).height(30.0).radius(RADIUS_SM).background(ACCENT))
							.cursor(CursorShape::Pointer)
							.on_click(toggle_wifi.clone()),
					),
			)
	};

	// --- Layout -----------------------------------------------------------
	let left_column = Column::new()
		.style(style_card())
		.padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
		.gap(PANE_GAP as u32)
		.child(status_card)
		.child_when(move || selected_ssid.get().is_empty(), build_editor_empty)
		.child_when(move || !selected_ssid.get().is_empty(), build_editor_content);

	let right_column = Column::new()
		.style(style_card())
		.padding(CARD_PADDING_COMPACT as u32, CARD_PADDING_COMPACT as u32)
		.gap(8)
		.child(right_header)
		.child(
			Text::new(move || subtitle.get())
				.style(Style::new().color(TEXT_MUTED).font(type_label_small())),
		)
		.child_when(move || !wifi_enabled.get(), build_empty_state)
		.child_when(move || wifi_enabled.get(), move |_cx| {
			ScrollView::new(build_network_list(_cx)).style(Style::new().grow(1.0))
		});

		Column::new()
			.padding(CARD_PADDING as u32, CARD_PADDING_COMPACT as u32)
			.gap(PANE_GAP as u32)
			.style(Style::new().width(EXPANDED_W).height(EXPANDED_H))
			.child(wifi_header)
			.child(
				Row::new()
					.gap(PANE_GAP as u32)
					.align(Align::Start)
					.style(Style::new().grow(1.0))
					.child(left_column)
					.child(right_column),
			)
}

// Helpers -----------------------------------------------------------------

fn security_icon(security: WifiSecurity) -> &'static str {
	match security {
		WifiSecurity::Open | WifiSecurity::Owe | WifiSecurity::Unknown => "\u{f1eb}",
		_ => "\u{f023}",
	}
}

fn is_enterprise_security(security: WifiSecurity) -> bool {
	matches!(
		security,
		WifiSecurity::WpaEap | WifiSecurity::Wpa2Eap | WifiSecurity::Wpa3SuiteB192
	)

}
