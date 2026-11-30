//! Bevy 클라이언트입니다. 이 워크스페이스에서 Bevy를 사용하는 크레이트는 이것 하나입니다.
//!
//! PC: `cargo run -p warship_client` 또는 `cargo run -p warship_client -- --room duel --name Kang --server ws://127.0.0.1:7777`
//! `--new-room`을 주면 서버가 만든 새 방에 들어가고, 화면 왼쪽 위에 그 방의 코드가 나옵니다.
//! 웹: `cd crates/client && trunk serve` 뒤에 `http://127.0.0.1:8080/` 열기. 주소에 `?room=duel&name=Kang&server=ws://127.0.0.1:7777`을 붙이면 바로 입장합니다.
//!
//! 서버가 Tick마다 보내는, 내 진영에 보이는 방의 상태를 받아서 비스듬히 내려다본 3D 도형으로 그립니다. 카메라는 내 배를 따라가고, 방향키나 창의 가장자리로 화면을 옮기고, Space로 내 배로 돌아오고, 마우스 휠로 거리를 바꿉니다. 오른쪽 아래에 미니맵이 있습니다.
//! 오른쪽 클릭으로 배가 갈 지점을 정합니다. 무기는 스스로 쏩니다. 상점과 스킬은 단축키로 씁니다.
//! 실행 인자 없이 시작하면 시작 화면에서 이름과 방 코드를 받습니다. 방 안에서 Esc를 누르면 나갈지 묻고, Enter로 확인하면 시작 화면으로 돌아옵니다.
//! 기기는 마지막 이름과 방, 자리의 표식을 기억합니다. 그래서 다시 실행해서 같은 방에 들어가면 같은 배로 돌아갑니다.
//! 읽는 순서는 `main`(한 프레임의 순서), `start`, `net`, `storage`, `draw`, `camera`, `minimap`, `hud`입니다.

mod camera;
mod draw;
mod effects;
mod floats;
mod hud;
mod minimap;
mod mounts;
mod net;
mod scores;
mod shapes;
mod shop;
mod sound;
mod start;
mod storage;
mod ui;
mod water;

use bevy::prelude::*;
use warship_client_core::LaunchOptions;

/// 지금 보이는 화면입니다.
#[derive(Resource, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// 이름과 방 코드를 받는 시작 화면입니다.
    Start,
    /// 방의 화면입니다. 접속 상태(`net::Net`)가 있습니다.
    Room,
}

/// 에셋 폴더의 경로입니다. 빌드할 때 본 파일 목록(`ui::has`)과 실행할 때 읽는 폴더가 같아야 합니다.
///
/// 엔진은 실행 파일의 옆(cargo로 실행하면 이 크레이트의 폴더)에서 `assets`를 찾습니다. PC에서 실행 파일을 직접 실행했는데
/// 그 옆에 `assets`가 없으면, 빌드할 때의 이 크레이트의 `assets`를 씁니다. 웹에서는 페이지의 옆의 `assets`입니다.
fn asset_folder() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let by_cargo = ["BEVY_ASSET_ROOT", "CARGO_MANIFEST_DIR"]
            .iter()
            .any(|name| std::env::var_os(name).is_some());
        let beside = std::env::current_exe()
            .ok()
            .and_then(|exe| Some(exe.parent()?.join("assets").is_dir()));
        if !by_cargo && beside != Some(true) {
            return concat!(env!("CARGO_MANIFEST_DIR"), "/assets").to_string();
        }
    }
    "assets".to_string()
}

fn main() {
    let launch = read_launch_options();
    let mut app = App::new();
    let plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "WARSHIP".to_string(),
            // 웹에서는 index.html의 이 캔버스에 그립니다. PC에서는 무시됩니다.
            canvas: Some("#bevy".to_string()),
            fit_canvas_to_parent: true,
            ..default()
        }),
        ..default()
    });
    let plugins = plugins.set(AssetPlugin {
        file_path: asset_folder(),
        // 에셋의 옆에 설정 파일(`.meta`)을 두지 않습니다. 찾지 않게 해서, 없는 파일에도 첫 페이지를 돌려주는 웹 서버에서
        // 그 응답을 설정 파일로 읽다가 에셋을 불러오지 못하는 일을 막습니다.
        meta_check: bevy::asset::AssetMetaCheck::Never,
        ..default()
    });
    app.add_plugins(plugins);
    app.add_plugins(bevy::pbr::MaterialPlugin::<water::WaterMaterial>::default());
    net::install(&mut app, launch);
    let in_room = resource_equals(Screen::Room);
    app.insert_resource(ClearColor(draw::SEA))
        .insert_resource(Screen::Start)
        .init_resource::<camera::Rig>()
        .init_resource::<net::LeavePrompt>()
        .init_resource::<shop::ShopOpen>()
        .init_resource::<sound::Heard>()
        .add_systems(
            Startup,
            (
                draw::setup,
                effects::setup,
                floats::setup,
                hud::setup,
                start::setup,
                minimap::setup,
                shop::setup,
                mounts::setup,
                scores::setup,
            ),
        )
        .add_systems(
            PostUpdate,
            (
                ui::dress_text,
                // 바탕 그림은 이번 프레임의 배치와 겹치는 순서의 계산에 들어가야 합니다.
                ui::back_panels
                    .before(bevy::ui::UiSystems::Prepare)
                    .before(bevy::ui::UiSystems::Stack),
            ),
        )
        .add_systems(
            Update,
            (
                effects::clear.run_if(resource_equals(Screen::Start)),
                effects::animate_puffs,
            ),
        )
        // 모형은 `Update` 뒤에 생기므로, 색은 그 뒤에 입혀서 모형이 자기 색으로 그려지는 프레임이 없게 합니다.
        .add_systems(
            PostUpdate,
            draw::tint_models.run_if(resource_equals(Screen::Room)),
        )
        .add_systems(
            Update,
            (
                start::type_keys.run_if(resource_equals(Screen::Start)),
                net::open_room.run_if(resource_exists::<start::Pending>),
                (
                    net::pump_network,
                    net::order_moves,
                    hud::order_commands,
                    shop::use_shop,
                    mounts::use_mounts,
                    net::leave_room,
                    draw::build_scenery,
                    draw::sync_pieces,
                    draw::dress_pieces,
                    effects::spawn_effects,
                    camera::steer_camera,
                    draw::draw_overlays,
                )
                    .chain()
                    .run_if(in_room),
                net::close_room.run_if(resource_exists::<net::Closing>),
                draw::clear_room.run_if(resource_equals(Screen::Start)),
                draw::show_status,
                draw::show_prompt,
                scores::show_scores,
                sound::play_sounds,
                sound::play_music,
                hud::show_top,
                hud::show_tip,
                hud::show_hud,
                hud::show_labels.after(camera::steer_camera),
                floats::show_floats.after(camera::steer_camera),
                start::show_start,
                minimap::show_minimap,
                shop::show_shop,
                mounts::show_mounts,
            )
                .chain(),
        )
        .run();
}

/// PC에서는 실행 인자를 읽습니다. 잘못된 인자는 이유와 함께 돌려주고, 화면이 그 이유를 보여 줍니다.
#[cfg(not(target_arch = "wasm32"))]
fn read_launch_options() -> Result<LaunchOptions, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    LaunchOptions::parse(&args)
}

/// 웹에서는 페이지 주소의 쿼리(`?room=duel&name=Kang&server=wss://example.test`)를 읽습니다.
/// 쿼리가 없으면 기본 서버를 쓰고, 시작 화면에서 이름과 방 코드를 받습니다.
#[cfg(target_arch = "wasm32")]
fn read_launch_options() -> Result<LaunchOptions, String> {
    let search = web_sys::window().and_then(|window| window.location().search().ok());
    LaunchOptions::from_query(&search.unwrap_or_default())
}
