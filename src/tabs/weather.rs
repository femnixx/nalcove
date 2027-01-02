//! Tab 17 — Weather. Open-Meteo current/hourly/daily forecast with
//! geocoding and IP auto-locate. Persists the saved city/coordinates to
//! `~/.config/notch-niri/weather.json`, matching the legacy WeatherTab.
//! All network calls run on background threads and are polled by the UI
//! timer. No session-lock or screen-lock APIs.

use crate::shell::TabLayout;
use crate::theme::*;
use crate::ui::m3_card;
use crabshell::prelude::*;
use serde::Deserialize;
use std::sync::{Arc, Mutex};

#[derive(Deserialize)]
struct ForecastResponse {
    current: Current,
    daily: Daily,
    hourly: Hourly,
    #[serde(default)]
    elevation: Option<f64>,
    #[serde(default)]
    timezone_abbreviation: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
    #[serde(default)]
    utc_offset_seconds: Option<i32>,
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: f64,
    apparent_temperature: f64,
    weather_code: u8,
    wind_speed_10m: f64,
}

#[derive(Deserialize)]
struct Daily {
    time: Vec<String>,
    weather_code: Vec<u8>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
    sunrise: Vec<String>,
    sunset: Vec<String>,
    #[serde(default)]
    uv_index_max: Vec<Option<f64>>,
}

#[derive(Deserialize)]
struct Hourly {
    time: Vec<String>,
    weather_code: Vec<u8>,
    temperature_2m: Vec<f64>,
    #[serde(default)]
    precipitation_probability: Vec<Option<u8>>,
}

#[derive(Deserialize)]
struct GeoResponse {
    #[serde(default)]
    results: Vec<GeoResult>,
}

#[derive(Deserialize)]
struct GeoResult {
    name: String,
    #[serde(default)]
    admin1: Option<String>,
    latitude: f64,
    longitude: f64,
}

#[derive(Deserialize)]
struct IpResponse {
    status: String,
    city: Option<String>,
    #[serde(rename = "regionName", default)]
    region_name: Option<String>,
    lat: f64,
    lon: f64,
}

#[derive(Clone, PartialEq)]
struct Day {
    date: String,
    label: String,
    glyph: String,
    condition: String,
    min: String,
    max: String,
}

#[derive(Clone, PartialEq)]
struct Hour {
    time: String,
    glyph: String,
    condition: String,
    temp: String,
    precip: Option<u8>,
}

#[derive(Clone, Copy)]
enum JobKind {
    Weather,
    Geocode,
    Auto,
}

fn config_path() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    format!("{home}/.config/notch-niri/weather.json")
}

fn load_location() -> Option<(String, f64, f64)> {
    let text = std::fs::read_to_string(config_path()).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let name = value.get("name")?.as_str()?.to_string();
    let lat = value.get("lat")?.as_f64()?;
    let lon = value.get("lon")?.as_f64()?;
    Some((name, lat, lon))
}

fn save_location(name: &str, lat: f64, lon: f64) {
    let dir = config_path();
    let dir = dir.rsplit_once('/').map(|(p, _)| p).unwrap_or(".");
    let _ = std::fs::create_dir_all(dir);
    let value = serde_json::json!({ "name": name, "lat": lat, "lon": lon });
    let _ = std::fs::write(config_path(), value.to_string());
}

fn curl_output(args: &[&str]) -> String {
    std::process::Command::new("curl")
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn fetch_weather(lat: f64, lon: f64) -> String {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
		 &current=temperature_2m,apparent_temperature,weather_code,wind_speed_10m\
		 &hourly=temperature_2m,weather_code,precipitation_probability\
		 &daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,uv_index_max\
		 &timezone=auto&forecast_days=6&forecast_hours=24"
    );
    curl_output(&["-s", "--max-time", "8", &url])
}

fn fetch_geocode(query: &str) -> String {
    let output = std::process::Command::new("curl")
        .args(["-sG", "--max-time", "6"])
        .arg("https://geocoding-api.open-meteo.com/v1/search")
        .arg("--data-urlencode")
        .arg(format!("name={query}"))
        .arg("--data-urlencode")
        .arg("count=1")
        .arg("--data-urlencode")
        .arg("format=json")
        .output();
    match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => String::new(),
    }
}

fn fetch_auto() -> String {
    curl_output(&[
        "-s",
        "--max-time",
        "6",
        "http://ip-api.com/json/?fields=status,city,regionName,lat,lon",
    ])
}

fn parse_geocode(text: &str) -> Option<(String, f64, f64)> {
    let response: GeoResponse = serde_json::from_str(text).ok()?;
    let result = response.results.into_iter().next()?;
    let label = match result.admin1 {
        Some(admin1) if !admin1.is_empty() => format!("{}, {}", result.name, admin1),
        _ => result.name,
    };
    Some((label, result.latitude, result.longitude))
}

fn parse_auto(text: &str) -> Option<(String, f64, f64)> {
    let response: IpResponse = serde_json::from_str(text).ok()?;
    if response.status != "success" {
        return None;
    }
    let city = response.city.unwrap_or_else(|| "Unknown".to_string());
    let label = match response.region_name {
        Some(region) if !region.is_empty() => format!("{city}, {region}"),
        _ => city,
    };
    Some((label, response.lat, response.lon))
}

fn wmo_description(code: u8) -> String {
    if code == 0 {
        "Clear Sky".to_string()
    } else if code <= 3 {
        "Partly Cloudy".to_string()
    } else if code <= 48 {
        "Foggy".to_string()
    } else if code <= 57 {
        "Drizzle".to_string()
    } else if code <= 67 {
        "Rain".to_string()
    } else if code <= 77 {
        "Snow".to_string()
    } else if code <= 82 {
        "Rain Showers".to_string()
    } else if code >= 95 {
        "Thunderstorm".to_string()
    } else {
        "Cloudy".to_string()
    }
}

fn wmo_glyph(code: u8) -> &'static str {
    if code == 0 {
        "wb_sunny"
    } else if code <= 3 {
        "partly_cloudy_day"
    } else if code <= 48 {
        "partly_cloudy_day"
    } else if code <= 67 || (80..=82).contains(&code) {
        "water_drop"
    } else if code <= 77 {
        "ac_unit"
    } else if code >= 95 {
        "flash_on"
    } else {
        "partly_cloudy_day"
    }
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m as i64 - 3 } else { m as i64 + 9 };
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn day_name(iso: &str) -> &'static str {
    let mut parts = iso.split('-');
    let y: i64 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1970);
    let m: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let d: u32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let days = days_from_civil(y, m, d);
    const NAMES: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    NAMES[((days % 7) + 7) as usize % 7]
}

fn format_utc_offset(seconds: i32) -> String {
    let sign = if seconds < 0 { '-' } else { '+' };
    let abs = seconds.abs();
    let hours = abs / 3600;
    let minutes = (abs % 3600) / 60;
    if minutes > 0 {
        format!("GMT{}{}:{:02}", sign, hours, minutes)
    } else {
        format!("GMT{}{}", sign, hours)
    }
}

fn timezone_label(data: &ForecastResponse) -> String {
    if let Some(seconds) = data.utc_offset_seconds {
        if seconds != 0 {
            return format_utc_offset(seconds);
        }
    }
    data.timezone_abbreviation
        .clone()
        .or_else(|| data.timezone.clone())
        .unwrap_or_else(|| "--".to_string())
}

fn apply_weather(
    data: ForecastResponse,
    temp: &Signal<String>,
    condition: &Signal<String>,
    icon: &Signal<String>,
    feels_like: &Signal<String>,
    temp_min: &Signal<String>,
    temp_max: &Signal<String>,
    wind: &Signal<String>,
    sunrise: &Signal<String>,
    sunset: &Signal<String>,
    elevation: &Signal<String>,
    uv: &Signal<String>,
    timezone: &Signal<String>,
    daily: &Signal<Vec<Day>>,
    hourly: &Signal<Vec<Hour>>,
) {
    let current = &data.current;
    temp.set(format!("{}°C", current.temperature_2m.round()));
    condition.set(wmo_description(current.weather_code));
    icon.set(wmo_glyph(current.weather_code).to_string());
    feels_like.set(format!("{}°C", current.apparent_temperature.round()));
    wind.set(format!("{} km/h", current.wind_speed_10m.round()));
    elevation.set(format!("{} m", data.elevation.unwrap_or(0.0).round()));
    timezone.set(timezone_label(&data));

    let mut days = Vec::new();
    let count = data.daily.time.len().min(6);
    for i in 0..count {
        let date = data.daily.time[i].clone();
        let label = if i == 0 {
            "Today".to_string()
        } else {
            let number = date.rsplit('-').next().unwrap_or("");
            format!("{} {}", day_name(&date), number)
        };
        let code = data.daily.weather_code.get(i).copied().unwrap_or(0);
        let min = data.daily.temperature_2m_min.get(i).copied().unwrap_or(0.0);
        let max = data.daily.temperature_2m_max.get(i).copied().unwrap_or(0.0);
        days.push(Day {
            date: date.clone(),
            label,
            glyph: wmo_glyph(code).to_string(),
            condition: wmo_description(code),
            min: format!("{}°", min.round()),
            max: format!("{}°", max.round()),
        });
    }
    if let Some(min) = data.daily.temperature_2m_min.first() {
        temp_min.set(format!("{}°C", min.round()));
    }
    if let Some(max) = data.daily.temperature_2m_max.first() {
        temp_max.set(format!("{}°C", max.round()));
    }
    if let Some(sunrise_time) = data.daily.sunrise.first() {
        sunrise.set(sunrise_time.split('T').nth(1).unwrap_or("--").to_string());
    }
    if let Some(sunset_time) = data.daily.sunset.first() {
        sunset.set(sunset_time.split('T').nth(1).unwrap_or("--").to_string());
    }
    if let Some(uv_value) = data.daily.uv_index_max.first().and_then(|v| *v) {
        uv.set(format!("{:.1}", uv_value));
    }
    daily.set(days);

    let mut hours = Vec::new();
    let hour_count = data.hourly.time.len().min(12);
    for i in 0..hour_count {
        let time = data.hourly.time[i]
            .split('T')
            .nth(1)
            .unwrap_or(&data.hourly.time[i])
            .to_string();
        let code = data.hourly.weather_code[i];
        let precip = data
            .hourly
            .precipitation_probability
            .get(i)
            .copied()
            .flatten();
        hours.push(Hour {
            time: time.clone(),
            glyph: wmo_glyph(code).to_string(),
            condition: wmo_description(code),
            temp: format!("{}°C", data.hourly.temperature_2m[i].round()),
            precip,
        });
    }
    hourly.set(hours);
}

fn spawn_job(
    slot: &Arc<Mutex<Option<(JobKind, String)>>>,
    kind: JobKind,
    run: impl FnOnce() -> String + Send + 'static,
) {
    let slot = slot.clone();
    std::thread::spawn(move || {
        let output = run();
        if let Ok(mut slot) = slot.lock() {
            *slot = Some((kind, output));
        }
    });
}

fn metric_row(
    icon_glyph: &'static str,
    label: &'static str,
    value: Signal<String>,
    theme: Memo<Theme>,
) -> Row {
    Row::new()
        .gap(7)
        .align(Align::Center)
        .style(Style::new().height(22.0))
        .child(
            Text::new(icon_glyph).style(
                Style::new()
                    .font(icon(10.0))
                    .color(theme.get().palette.accent),
            ),
        )
        .child(
            Text::new(label).elide(Elide::End).style(
                Style::new()
                    .font(type_body_small())
                    .color(theme.get().palette.text_muted)
                    .grow(1.0),
            ),
        )
        .child(
            Text::new(move || value.get()).style(
                Style::new()
                    .font(text_bold(11.0))
                    .color(theme.get().palette.text),
            ),
        )
}

fn segment_button(
    label: &'static str,
    target: &'static str,
    mode: Signal<String>,
    theme: Memo<Theme>,
) -> Button {
    let mode_text = mode.clone();
    let mode_style = mode.clone();
    Button::new(Text::new(label).style(move || {
        let active = mode_text.get() == target;
        Style::new()
            .color(if active {
                theme.get().on_accent()
            } else {
                theme.get().palette.text_muted
            })
            .font(if active { text_bold(11.0) } else { text(11.0) })
    }))
    .style(move || {
        let active = mode_style.get() == target;
        Style::new()
            .height(28.0)
            .grow(1.0)
            .radius(RADIUS_SM)
            .background(if active {
                theme.get().palette.accent
            } else {
                Color::rgba(0, 0, 0, 0)
            })
            .border(
                1.0,
                if active {
                    theme.get().palette.accent
                } else {
                    Color::rgba(0, 0, 0, 0)
                },
            )
            .color(theme.get().palette.text)
    })
    .cursor(CursorShape::Pointer)
    .on_click(move |_| mode.set(target.to_string()))
}

fn daily_row(day: Memo<Day>, theme: Memo<Theme>) -> Row {
    let label = {
        let day = day.clone();
        move || day.get().label.clone()
    };
    let glyph = {
        let day = day.clone();
        move || day.get().glyph.clone()
    };
    let condition = {
        let day = day.clone();
        move || day.get().condition.clone()
    };
    let min = {
        let day = day.clone();
        move || day.get().min.clone()
    };
    let max = {
        let day = day.clone();
        move || day.get().max.clone()
    };
    Row::new()
        .justify(Justify::SpaceBetween)
        .align(Align::Center)
        .style(
            Style::new()
                .height(34.0)
                .padding(0, 10)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .radius(9.0),
        )
        .child(
            Text::new(label).elide(Elide::End).style(
                Style::new()
                    .font(text_bold(11.0))
                    .color(theme.get().palette.text)
                    .width(56.0),
            ),
        )
        .child(
            Row::new()
                .gap(6)
                .align(Align::Center)
                .style(Style::new().grow(1.0))
                .child(
                    Text::new(glyph).style(
                        Style::new()
                            .font(icon(12.0))
                            .color(theme.get().palette.accent),
                    ),
                )
                .child(
                    Text::new(condition).elide(Elide::End).style(
                        Style::new()
                            .font(type_label_small())
                            .color(theme.get().palette.text_muted),
                    ),
                ),
        )
        .child(
            Row::new()
                .gap(6)
                .align(Align::Center)
                .child(
                    Text::new(min).style(
                        Style::new()
                            .font(type_label_small())
                            .color(theme.get().palette.text_muted),
                    ),
                )
                .child(
                    Text::new(max).style(
                        Style::new()
                            .font(text_bold(11.0))
                            .color(theme.get().palette.text),
                    ),
                ),
        )
}

fn hourly_row(hour: Memo<Hour>, theme: Memo<Theme>) -> Row {
    let time = {
        let hour = hour.clone();
        move || hour.get().time.clone()
    };
    let glyph = {
        let hour = hour.clone();
        move || hour.get().glyph.clone()
    };
    let condition = {
        let hour = hour.clone();
        move || {
            let hour = hour.get();
            match hour.precip {
                Some(precip) if precip > 0 => format!("{} {}%", hour.condition, precip),
                _ => hour.condition.clone(),
            }
        }
    };
    let temp = {
        let hour = hour.clone();
        move || hour.get().temp.clone()
    };
    Row::new()
        .justify(Justify::SpaceBetween)
        .align(Align::Center)
        .style(
            Style::new()
                .height(30.0)
                .padding(0, 10)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .radius(9.0),
        )
        .child(
            Text::new(time).elide(Elide::End).style(
                Style::new()
                    .font(text_bold(11.0))
                    .color(theme.get().palette.text)
                    .width(56.0),
            ),
        )
        .child(
            Row::new()
                .gap(6)
                .align(Align::Center)
                .style(Style::new().grow(1.0))
                .child(
                    Text::new(glyph).style(
                        Style::new()
                            .font(icon(12.0))
                            .color(theme.get().palette.accent),
                    ),
                )
                .child(
                    Text::new(condition).elide(Elide::End).style(
                        Style::new()
                            .font(type_label_small())
                            .color(theme.get().palette.text_muted),
                    ),
                ),
        )
        .child(
            Text::new(temp).style(
                Style::new()
                    .font(text_bold(11.0))
                    .color(theme.get().palette.text),
            ),
        )
}

pub fn fetch_current_now() -> (String, String, String) {
    let loc = load_location().or_else(|| parse_auto(&fetch_auto()));
    let Some((name, lat, lon)) = loc else {
        return (
            "--°".to_string(),
            "Weather unavailable".to_string(),
            "Unknown".to_string(),
        );
    };
    let text = fetch_weather(lat, lon);
    let Ok(data) = serde_json::from_str::<ForecastResponse>(&text) else {
        return ("--°".to_string(), "Weather unavailable".to_string(), name);
    };
    (
        format!("{}°C", data.current.temperature_2m.round()),
        wmo_description(data.current.weather_code),
        name,
    )
}

pub fn weather_tab(cx: &Cx, theme: Memo<Theme>, layout: TabLayout) -> Column {
    let location = cx.signal(String::new());
    let lat = cx.signal(0.0f64);
    let lon = cx.signal(0.0f64);
    let has_location = cx.signal(false);
    let loading = cx.signal(false);
    let temp = cx.signal("--°C".to_string());
    let condition = cx.signal(String::new());
    let current_icon = cx.signal("partly_cloudy_day".to_string());
    let feels_like = cx.signal("--".to_string());
    let temp_min = cx.signal("--".to_string());
    let temp_max = cx.signal("--".to_string());
    let wind = cx.signal("--".to_string());
    let sunrise = cx.signal("--".to_string());
    let sunset = cx.signal("--".to_string());
    let elevation = cx.signal("--".to_string());
    let uv = cx.signal("--".to_string());
    let timezone = cx.signal("--".to_string());
    let daily = cx.signal(Vec::<Day>::new());
    let hourly = cx.signal(Vec::<Hour>::new());
    let forecast_mode = cx.signal("Daily".to_string());
    let city_input = cx.signal(String::new());

    let job_slot: Arc<Mutex<Option<(JobKind, String)>>> = Arc::new(Mutex::new(None));

    let start_weather = {
        let job_slot = job_slot.clone();
        let lat = lat.clone();
        let lon = lon.clone();
        let loading = loading.clone();
        move || {
            loading.set(true);
            let lat = lat.get();
            let lon = lon.get();
            spawn_job(&job_slot, JobKind::Weather, move || fetch_weather(lat, lon));
        }
    };

    let start_geocode = {
        let job_slot = job_slot.clone();
        move |query: String| {
            loading.set(true);
            spawn_job(&job_slot, JobKind::Geocode, move || fetch_geocode(&query));
        }
    };

    let start_auto = {
        let job_slot = job_slot.clone();
        move || {
            loading.set(true);
            spawn_job(&job_slot, JobKind::Auto, fetch_auto);
        }
    };

    let handle_job = {
        let location = location.clone();
        let lat = lat.clone();
        let lon = lon.clone();
        let has_location = has_location.clone();
        let temp = temp.clone();
        let condition = condition.clone();
        let current_icon = current_icon.clone();
        let feels_like = feels_like.clone();
        let temp_min = temp_min.clone();
        let temp_max = temp_max.clone();
        let wind = wind.clone();
        let sunrise = sunrise.clone();
        let sunset = sunset.clone();
        let elevation = elevation.clone();
        let uv = uv.clone();
        let timezone = timezone.clone();
        let daily = daily.clone();
        let hourly = hourly.clone();
        let loading = loading.clone();
        let start_weather = start_weather.clone();
        move |(kind, text): (JobKind, String)| match kind {
            JobKind::Weather => {
                match serde_json::from_str::<ForecastResponse>(&text) {
                    Ok(data) => apply_weather(
                        data,
                        &temp,
                        &condition,
                        &current_icon,
                        &feels_like,
                        &temp_min,
                        &temp_max,
                        &wind,
                        &sunrise,
                        &sunset,
                        &elevation,
                        &uv,
                        &timezone,
                        &daily,
                        &hourly,
                    ),
                    Err(_) => condition.set("Weather unavailable".to_string()),
                }
                loading.set(false);
            }
            JobKind::Geocode => match parse_geocode(&text) {
                Some((name, new_lat, new_lon)) => {
                    save_location(&name, new_lat, new_lon);
                    location.set(name);
                    lat.set(new_lat);
                    lon.set(new_lon);
                    has_location.set(true);
                    daily.set(Vec::new());
                    hourly.set(Vec::new());
                    temp.set("--°C".to_string());
                    condition.set("Loading...".to_string());
                    current_icon.set("partly_cloudy_day".to_string());
                    start_weather();
                }
                None => {
                    condition.set("City not found".to_string());
                    loading.set(false);
                }
            },
            JobKind::Auto => match parse_auto(&text) {
                Some((name, new_lat, new_lon)) => {
                    save_location(&name, new_lat, new_lon);
                    location.set(name);
                    lat.set(new_lat);
                    lon.set(new_lon);
                    has_location.set(true);
                    daily.set(Vec::new());
                    hourly.set(Vec::new());
                    temp.set("--°C".to_string());
                    condition.set("Loading...".to_string());
                    current_icon.set("partly_cloudy_day".to_string());
                    start_weather();
                }
                None => {
                    condition.set("Auto-locate failed".to_string());
                    loading.set(false);
                }
            },
        }
    };

    let job_slot_poll = job_slot.clone();
    let handle_job_poll = handle_job;
    cx.interval(Duration::from_millis(500), move || {
        if let Ok(mut slot) = job_slot_poll.lock() {
            if let Some(job) = slot.take() {
                handle_job_poll(job);
            }
        }
    });

    if let Some((name, saved_lat, saved_lon)) = load_location() {
        location.set(name);
        lat.set(saved_lat);
        lon.set(saved_lon);
        has_location.set(true);
        start_weather();
    }

    let badge_loc = has_location.clone();
    let temp_loc = has_location.clone();
    let condition_loc = has_location.clone();
    let subtitle_loc = has_location.clone();
    let refresh_loc = has_location.clone();

    let hero_card = m3_card(theme)
        .gap(10)
        .child(
            Row::new()
                .justify(Justify::SpaceBetween)
                .align(Align::Center)
                .child(
                    Row::new()
                        .gap(12)
                        .align(Align::Center)
                        .child(
                            Column::new()
                                .align(Align::Center)
                                .justify(Justify::Center)
                                .style(
                                    Style::new()
                                        .width(44.0)
                                        .height(44.0)
                                        .radius(RADIUS_MD)
                                        .background(theme.get().palette.surface_alt)
                                        .border(1.0, theme.get().palette.border),
                                )
                                .child(
                                    Text::new(move || {
                                        if badge_loc.get() {
                                            current_icon.get()
                                        } else {
                                            "cloud".to_string()
                                        }
                                    })
                                    .style(
                                        Style::new()
                                            .font(icon(20.0))
                                            .color(theme.get().palette.accent),
                                    ),
                                ),
                        )
                        .child(
                            Column::new()
                                .gap(2)
                                .style(Style::new().grow(1.0))
                                .child(
                                    Row::new()
                                        .gap(8)
                                        .align(Align::Center)
                                        .child(
                                            Text::new(move || {
                                                if temp_loc.get() {
                                                    temp.get()
                                                } else {
                                                    "No location set".to_string()
                                                }
                                            })
                                            .style(
                                                Style::new()
                                                    .font(type_headline_small())
                                                    .color(theme.get().palette.text),
                                            ),
                                        )
                                        .child(
                                            Text::new(move || condition.get())
                                                .style(
                                                    Style::new()
                                                        .font(type_body_medium())
                                                        .color(theme.get().palette.accent),
                                                )
                                                .visible(move || condition_loc.get()),
                                        ),
                                )
                                .child(
                                    Text::new(move || {
                                        if subtitle_loc.get() {
                                            location.get()
                                        } else {
                                            "Add your address or enable auto-locate below."
                                                .to_string()
                                        }
                                    })
                                    .elide(Elide::End)
                                    .style(
                                        Style::new()
                                            .font(type_body_small())
                                            .color(theme.get().palette.text_muted),
                                    ),
                                ),
                        ),
                )
                .child(
                    Button::new(crate::ui::icon_text_fn(
                        move || crate::icons::Icon::Settings,
                        move || false,
                        move || theme.get().palette.accent,
                        11.0,
                    ))
                    .style(
                        Style::new()
                            .width(28.0)
                            .height(28.0)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface_alt)
                            .border(1.0, theme.get().palette.border)
                            .color(theme.get().palette.text),
                    )
                    .cursor(CursorShape::Pointer)
                    .visible(move || refresh_loc.get())
                    .on_click(move |_| start_weather()),
                ),
        )
        .child(
            Row::new()
                .gap(8)
                .align(Align::Center)
                .style(Style::new().height(34.0))
                .child(
                    TextInput::new(city_input.clone())
                        .placeholder("Enter city (e.g. Malang) + Enter...")
                        .style(
                            Style::new()
                                .grow(1.0)
                                .height(34.0)
                                .padding(0, 12)
                                .radius(RADIUS_SM)
                                .background(theme.get().palette.surface_alt)
                                .border(1.0, theme.get().palette.border)
                                .color(theme.get().palette.text)
                                .font(type_body_small()),
                        )
                        .on_accept(move |_cx, text| {
                            let query = text.trim().to_string();
                            city_input.set(String::new());
                            if !query.is_empty() {
                                start_geocode(query);
                            }
                        }),
                )
                .child(
                    Button::new(
                        Row::new()
                            .gap(5)
                            .align(Align::Center)
                            .child(crate::ui::icon_text_fn(
                                move || crate::icons::Icon::Settings,
                                move || false,
                                move || theme.get().palette.accent,
                                10.0,
                            ))
                            .child(
                                Text::new("Auto").style(
                                    Style::new()
                                        .font(text_bold(11.0))
                                        .color(theme.get().palette.text),
                                ),
                            ),
                    )
                    .style(
                        Style::new()
                            .height(34.0)
                            .padding(0, 14)
                            .radius(RADIUS_SM)
                            .background(theme.get().palette.surface_alt)
                            .border(1.0, theme.get().palette.accent)
                            .color(theme.get().palette.text),
                    )
                    .cursor(CursorShape::Pointer)
                    .on_click(move |_| start_auto()),
                ),
        );

    let metrics_card = m3_card(theme).style(Style::new().grow(1.0)).child(
        Row::new()
            .gap(24)
            .align(Align::Stretch)
            .style(Style::new().grow(1.0))
            .child(
                Column::new()
                    .style(Style::new().grow(1.0))
                    .justify(Justify::SpaceBetween)
                    .child(metric_row(
                        "device_thermostat",
                        "Feels Like",
                        feels_like.clone(),
                        theme,
                    ))
                    .child(metric_row(
                        "arrow_upward",
                        "Temperature Max",
                        temp_max.clone(),
                        theme,
                    ))
                    .child(metric_row("wb_twilight", "Sunrise", sunrise.clone(), theme))
                    .child(metric_row("height", "Elevation", elevation.clone(), theme))
                    .child(metric_row("add", "Timezone", timezone.clone(), theme)),
            )
            .child(
                Column::new()
                    .style(Style::new().grow(1.0))
                    .justify(Justify::SpaceBetween)
                    .child(metric_row(
                        "arrow_downward",
                        "Temperature Min",
                        temp_min.clone(),
                        theme,
                    ))
                    .child(metric_row("air", "Wind", wind.clone(), theme))
                    .child(metric_row("wb_twilight", "Sunset", sunset.clone(), theme))
                    .child(metric_row("brightness_6", "UV Index", uv.clone(), theme)),
            ),
    );

    let left_column = Column::new()
        .style(Style::new().grow(1.0).height(layout.content_height))
        .gap(PANE_GAP as u32)
        .child(hero_card)
        .child(metrics_card);

    // Proportional right-hand forecast column (47% of the available width);
    // the left column grows. All inner list widths derive from this so the
    // 658/716dp hub budget is never exceeded by fixed pixel columns.
    let right_w = ((layout.content_width - PANE_GAP as f32) * 0.47).max(200.0);
    let forecast_w = (right_w - 2.0 * CARD_PADDING).max(1.0);

    let toggle = Row::new()
        .gap(3)
        .padding(3, 3)
        .align(Align::Center)
        .style(
            Style::new()
                .width(forecast_w)
                .height(34.0)
                .radius(RADIUS_MD)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border),
        )
        .child(segment_button(
            "Daily",
            "Daily",
            forecast_mode.clone(),
            theme,
        ))
        .child(segment_button(
            "Hourly",
            "Hourly",
            forecast_mode.clone(),
            theme,
        ));

    let daily_empty = daily.clone();
    let hourly_empty = hourly.clone();
    let loading_loc = has_location.clone();
    let loading_loading = loading.clone();
    let loading_daily = daily.clone();
    let loading_hourly = hourly.clone();
    let area_loc = has_location.clone();
    let area_daily = daily.clone();
    let area_hourly = hourly.clone();
    let area_mode = forecast_mode.clone();

    let empty_state = Column::new()
        .style(Style::new().width(forecast_w).grow(1.0))
        .justify(Justify::Center)
        .align(Align::Center)
        .gap(6)
        .child(crate::ui::icon_text_fn(
            move || crate::icons::Icon::Settings,
            move || false,
            move || theme.get().palette.text_muted,
            24.0,
        ))
        .child(
            Text::new("No forecast yet").style(
                Style::new()
                    .font(type_body_medium())
                    .color(theme.get().palette.text_muted),
            ),
        )
        .child(
            Text::new("Search a city or use Auto").style(
                Style::new()
                    .font(type_body_small())
                    .color(theme.get().palette.text_muted),
            ),
        )
        .visible(move || {
            !has_location.get()
                || (!loading.get() && daily_empty.get().is_empty() && hourly_empty.get().is_empty())
        });

    let loading_state = Column::new()
        .style(Style::new().width(forecast_w).grow(1.0))
        .justify(Justify::Center)
        .align(Align::Center)
        .child(
            Text::new("Loading forecast...").style(
                Style::new()
                    .font(type_body_small())
                    .color(theme.get().palette.text_muted),
            ),
        )
        .visible(move || {
            loading_loc.get()
                && loading_loading.get()
                && loading_daily.get().is_empty()
                && loading_hourly.get().is_empty()
        });

    let daily_list = Column::new()
        .style(Style::new().width(forecast_w))
        .gap(2)
        .children_keyed(
            move || daily.get(),
            |d| d.date.clone(),
            move |_cx, day| daily_row(day, theme),
        );

    let hourly_list = Column::new()
        .style(Style::new().width(forecast_w))
        .gap(2)
        .children_keyed(
            move || hourly.get(),
            |h| h.time.clone(),
            move |_cx, hour| hourly_row(hour, theme),
        );

    let forecast_area = Column::new()
        .style(Style::new().width(forecast_w).grow(1.0))
        .child(
            ScrollView::new(daily_list)
                .style(Style::new().width(forecast_w).grow(1.0).clip(true))
                .visible(move || forecast_mode.get() == "Daily" && !area_daily.get().is_empty()),
        )
        .child(
            ScrollView::new(hourly_list)
                .style(Style::new().width(forecast_w).grow(1.0).clip(true))
                .visible(move || area_mode.get() == "Hourly" && !area_hourly.get().is_empty()),
        )
        .visible(move || {
            area_loc.get() && (!area_daily.get().is_empty() || !area_hourly.get().is_empty())
        });

    let right_column = Column::new()
        .style(
            Style::new()
                .width(right_w)
                .height(layout.content_height)
                .background(theme.get().palette.surface_alt)
                .border(1.0, theme.get().palette.border)
                .radius(RADIUS_LG),
        )
        .padding(CARD_PADDING as u32, CARD_PADDING as u32)
        .gap(10)
        .child(toggle)
        .child(empty_state)
        .child(loading_state)
        .child(forecast_area);

    Column::new()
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
                .child(right_column),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORECAST_JSON: &str = r#"{
		"current": {
			"temperature_2m": 29.4,
			"apparent_temperature": 36.1,
			"weather_code": 57,
			"wind_speed_10m": 4.2
		},
		"daily": {
			"time": ["2026-12-24", "2026-12-25"],
			"weather_code": [57, 61],
			"temperature_2m_max": [29.0, 30.0],
			"temperature_2m_min": [22.0, 21.0],
			"sunrise": ["2026-12-24T05:11:00+07:00", "2026-12-25T05:10:00+07:00"],
			"sunset": ["2026-12-24T17:46:00+07:00", "2026-12-25T17:46:00+07:00"],
			"uv_index_max": [8.8, null]
		},
		"hourly": {
			"time": ["2026-12-24T13:00", "2026-12-24T14:00"],
			"weather_code": [57, 61],
			"temperature_2m": [29.0, 28.0],
			"precipitation_probability": [40, 20]
		},
		"elevation": 435,
		"timezone_abbreviation": "WIB",
		"utc_offset_seconds": 25200
	}"#;

    #[test]
    fn parses_open_meteo_forecast() {
        let data: ForecastResponse = serde_json::from_str(FORECAST_JSON).unwrap();
        assert_eq!(data.current.temperature_2m, 29.4);
        assert_eq!(data.current.apparent_temperature, 36.1);
        assert_eq!(data.current.weather_code, 57);
        assert_eq!(data.current.wind_speed_10m, 4.2);
        assert_eq!(data.elevation, Some(435.0));
        assert_eq!(data.utc_offset_seconds, Some(25200));
        assert_eq!(data.daily.time.len(), 2);
        assert_eq!(data.hourly.time.len(), 2);
        assert_eq!(data.hourly.precipitation_probability[0], Some(40));
        assert_eq!(data.daily.uv_index_max[0], Some(8.8));
    }

    #[test]
    fn parses_geocoding_result() {
        let text = r#"{"results":[{"name":"Malang","admin1":"East Java","latitude":-7.9666,"longitude":112.6166}]}"#;
        let (label, lat, lon) = parse_geocode(text).unwrap();
        assert_eq!(label, "Malang, East Java");
        assert_eq!(lat, -7.9666);
        assert_eq!(lon, 112.6166);
        assert!(parse_geocode(r#"{"results":[]}"#).is_none());
    }

    #[test]
    fn parses_ip_location() {
        let text = r#"{"status":"success","city":"Jakarta","regionName":"Java","lat":-6.2088,"lon":106.8456}"#;
        let (label, lat, lon) = parse_auto(text).unwrap();
        assert_eq!(label, "Jakarta, Java");
        assert_eq!(lat, -6.2088);
        assert_eq!(lon, 106.8456);
        assert!(parse_auto(r#"{"status":"failed","city":null,"lat":0,"lon":0}"#).is_none());
    }

    #[test]
    fn weekday_names() {
        assert_eq!(day_name("2026-12-24"), "Thu");
        assert_eq!(day_name("2026-12-25"), "Fri");
    }

    #[test]
    fn utc_offsets() {
        assert_eq!(format_utc_offset(25200), "GMT+7");
        assert_eq!(format_utc_offset(-14400), "GMT-4");
    }
}

#[cfg(test)]
mod pill_weather_test {
    #[test]
    fn fetch_now() {
        let (t, c, _) = super::fetch_current_now();
        println!("WEATHER={} {}", t, c);
        assert!(!t.is_empty());
    }
}
