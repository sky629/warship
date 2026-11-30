//! 상점 창입니다. B 키로 열고 닫고, 탭을 눌러서 상점을 고르고, 줄을 왼쪽 클릭하면 그 줄의 명령을 보냅니다.
//!
//! 창은 화면의 왼쪽 위에 있습니다. 위에서부터 탭 줄, 열린 탭의 줄(아이콘, 이름, 짧은 설명, 값), 커서 아래의 줄의 설명입니다.
//! 창을 열면 내 배가 있는 상점의 탭이 열립니다. 내 배가 있는 상점의 탭은 초록색이고, 다른 상점의 줄은 흐립니다.
//! 자리는 `ShopWindow`가 정합니다. 그리는 자리와 클릭을 찾는 자리가 같은 계산을 씁니다.
//! 탭이 많으면 탭을 여러 줄에 나누어 놓습니다.
//! 줄이 창의 높이에 다 들어가지 않는 탭은 쪽으로 나뉘고, 설명의 오른쪽에 쪽의 번호가 나옵니다.
//! 다른 배가 이미 태운 캡틴의 줄은 흐리고, 설명 대신 그 사실을 적습니다.
//! 조건은 서버가 검사하고, 거절한 이유는 칸 줄의 위에 나옵니다.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use warship_client_core::{ShopTab, ShopWindow, first_tab, ko, shop_tabs, shops_near};
use warship_protocol::{Welcome, WireCommand, WireItem};

use crate::net::{CurrentFrame, Net};
use crate::ui::{self, BAD, DIM, GOLD, GOOD, LIT, Panel, SLOT, TEXT, words};

/// 상점 창의 상태입니다.
#[derive(Resource, Default)]
pub struct ShopOpen {
    pub open: bool,
    /// 열려 있는 탭의 번호입니다.
    pub tab: usize,
    /// 열려 있는 탭에서 보고 있는 쪽의 번호입니다.
    pub page: usize,
}

/// 상점 창의 바탕입니다.
#[derive(Component)]
pub struct ShopRoot;

pub fn setup(mut commands: Commands) {
    commands.spawn((
        ShopRoot,
        Panel,
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(ui::PANEL),
    ));
}

/// 내 배의 칸의 아이템입니다. 내 배가 없으면 비어 있습니다.
fn held(frame: &CurrentFrame) -> &[Option<WireItem>] {
    let me = frame.0.as_ref().and_then(|frame| frame.me.as_ref());
    me.map_or(&[], |me| &me.mounts)
}

/// 상점 창이 열려 있으면 그 탭들과 이 창에서의 자리입니다. `held`는 내 배의 칸의 아이템입니다.
fn open_shop(
    window: &Window,
    welcome: &Welcome,
    open: &ShopOpen,
    held: &[Option<WireItem>],
) -> Option<(Vec<ShopTab>, ShopWindow)> {
    open.open.then(|| {
        let tabs = shop_tabs(welcome, held);
        let tab = tabs.get(open.tab);
        let rows = tab.map_or(0, |tab| tab.rows.len());
        let lines = tab.map_or(0, ShopTab::detail_lines);
        let size = (window.width(), window.height());
        let shop = ShopWindow::in_window(size, tabs.len(), rows, lines, open.page);
        (tabs, shop)
    })
}

/// 커서가 열려 있는 상점 창 위에 있는지입니다.
pub fn under_cursor(window: &Window, welcome: &Welcome, open: &ShopOpen) -> bool {
    // 창의 자리는 칸의 아이템에 따라 달라지지 않습니다.
    let shop = open_shop(window, welcome, open, &[]).map(|(_, shop)| shop);
    let cursor = window.cursor_position();
    shop.zip(cursor)
        .is_some_and(|(shop, cursor)| shop.covers((cursor.x, cursor.y)))
}

/// B 키로 상점 창을 열고 닫고, 왼쪽 클릭한 탭을 열고, 왼쪽 클릭한 줄의 명령을 보냅니다.
/// 줄이 여러 쪽이면 상점 창 위에서 마우스 휠을 굴려서 쪽을 넘깁니다.
pub fn use_shop(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    scroll: Res<AccumulatedMouseScroll>,
    frame: Res<CurrentFrame>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut open: ResMut<ShopOpen>,
    mut net: NonSendMut<Net>,
) {
    let Some(welcome) = net.session.welcome().cloned() else {
        return;
    };
    if keys.just_pressed(KeyCode::KeyB) {
        open.open = !open.open;
        // 창을 열 때는 내 배가 있는 상점의 탭을 엽니다.
        let near = frame.0.as_ref().map(|frame| shops_near(&welcome, frame));
        open.tab = first_tab(&shop_tabs(&welcome, &[]), &near.unwrap_or_default());
        open.page = 0;
    }
    let shop = open_shop(&window, &welcome, &open, held(&frame));
    let (Some((tabs, shop)), Some(cursor)) = (shop, window.cursor_position()) else {
        return;
    };
    let cursor = (cursor.x, cursor.y);
    // 휠을 아래로 굴리면 다음 쪽입니다. 한 프레임에 한 쪽만 넘깁니다.
    if shop.covers(cursor) && scroll.delta.y != 0.0 {
        let last = shop.pages() - 1;
        open.page = if scroll.delta.y < 0.0 {
            (shop.page + 1).min(last)
        } else {
            shop.page.saturating_sub(1)
        };
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    if let Some(tab) = shop.tab_at(cursor) {
        open.tab = tab;
        open.page = 0;
    }
    let row = shop.row_at(cursor);
    let row = row.and_then(|row| tabs.get(open.tab)?.rows.get(row));
    if let Some(row) = row {
        net.send_command(row.order);
    }
}

/// 열려 있는 상점 창을 그립니다. 커서 아래의 줄은 밝게, 골드가 모자란 줄의 값은 붉게, 내 배가 없는 상점의 줄은 흐리게 보입니다.
pub fn show_shop(
    net: Option<NonSend<Net>>,
    frame: Res<CurrentFrame>,
    open: Res<ShopOpen>,
    assets: Res<AssetServer>,
    window: Single<&Window, With<PrimaryWindow>>,
    root: Single<(Entity, &mut Node), With<ShopRoot>>,
    mut commands: Commands,
) {
    let (root, mut node) = root.into_inner();
    commands.entity(root).despawn_children();
    let welcome = net.as_ref().and_then(|net| net.session.welcome());
    let shown = welcome
        .and_then(|welcome| Some((welcome, open_shop(&window, welcome, &open, held(&frame))?)));
    let Some((welcome, (tabs, shop))) = shown else {
        node.display = Display::None;
        return;
    };
    node.display = Display::Flex;
    node.left = px(shop.left);
    node.top = px(shop.top);
    node.width = px(shop.width());
    node.height = px(shop.height());
    let gold = frame.0.as_ref().and_then(|frame| frame.me.as_ref());
    let gold = gold.map_or(0, |me| me.gold);
    let near = frame.0.as_ref().map(|frame| shops_near(welcome, frame));
    let near = near.unwrap_or_default();
    let scores = frame.0.as_ref().map_or(&[][..], |frame| &frame.scores);
    let riders: Vec<u16> = scores.iter().filter_map(|score| score.captain).collect();
    let cursor = window.cursor_position().map(|cursor| (cursor.x, cursor.y));
    let lit = cursor.and_then(|cursor| shop.row_at(cursor));
    let tab = tabs.get(open.tab);
    let here = tab.is_some_and(|tab| near.contains(&tab.shop));
    // 설명 줄은 커서 아래의 줄의 설명이고, 내 배가 이 상점에 없으면 어디로 가야 하는지입니다.
    let detail = lit.and_then(|row| tab?.rows.get(row));
    let footer = match (here, tab, detail) {
        (false, Some(tab), _) => {
            let name = welcome
                .shops
                .get(tab.shop)
                .map_or("?", |shop| ko(&shop.name));
            format!("{name}에 가면 이 탭의 것을 살 수 있습니다")
        }
        (_, _, Some(row)) => row.detail.clone(),
        _ => String::new(),
    };
    let cell = |at: (f32, f32), size: (f32, f32)| Node {
        position_type: PositionType::Absolute,
        left: px(at.0),
        top: px(at.1),
        width: px(size.0),
        height: px(size.1),
        padding: UiRect::horizontal(px(6)),
        column_gap: px(8),
        align_items: AlignItems::Center,
        overflow: Overflow::clip(),
        ..default()
    };
    commands.entity(root).with_children(|parent| {
        for (index, tab) in tabs.iter().enumerate() {
            let at = shop.tab_place(index);
            let back = if index == open.tab { LIT } else { SLOT };
            let color = if near.contains(&tab.shop) { GOOD } else { TEXT };
            let size = (shop.tab_width() - 2.0, ShopWindow::TAB - 2.0);
            parent
                .spawn((cell(at, size), BackgroundColor(back)))
                .with_children(|tab_cell| {
                    tab_cell.spawn(words(tab.title.clone(), 12.0, color));
                });
        }
        let rows = tab.map_or(&[][..], |tab| &tab.rows);
        for (index, row) in rows
            .iter()
            .enumerate()
            .take(shop.shown().end)
            .skip(shop.shown().start)
        {
            let back = if lit == Some(index) { LIT } else { Color::NONE };
            let size = (ShopWindow::COLUMN, ShopWindow::ROW);
            // 캡틴 한 사람은 방 전체에서 배 한 척만 탑니다.
            let riding = matches!(row.order, WireCommand::HireCaptain { captain } if riders.contains(&captain));
            let name = if here && !riding { TEXT } else { DIM };
            let note = if riding {
                "이미 배에 타고 있습니다".to_string()
            } else {
                row.note.clone()
            };
            let dear = row.cost.is_some_and(|cost| cost > gold);
            let price = if dear { BAD } else { GOLD };
            parent
                .spawn((cell(shop.place(index), size), BackgroundColor(back)))
                .with_children(|line| {
                    ui::icon_tile(line, &assets, Some(&row.icon), 32.0);
                    // 글이 길면 글이 잘리고, 값은 줄어들지 않습니다.
                    let text = Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_width: px(0),
                        overflow: Overflow::clip(),
                        ..default()
                    };
                    line.spawn(text).with_children(|text| {
                        text.spawn(words(row.name.clone(), 14.0, name));
                        text.spawn(words(note, 11.0, DIM));
                    });
                    line.spawn(words(format!("{}g", row.price), 14.0, price));
                });
        }
        let size = (shop.width() - ShopWindow::FRAME * 2.0, shop.footer_height());
        parent
            .spawn(cell(shop.footer(), size))
            .with_children(|line| {
                let text = Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_width: px(0),
                    overflow: Overflow::clip(),
                    ..default()
                };
                line.spawn(text).with_children(|text| {
                    text.spawn(words(footer, 13.0, GOLD));
                });
                if shop.pages() > 1 {
                    let pages = format!("{} / {}쪽 (마우스 휠)", shop.page + 1, shop.pages());
                    let label = Node {
                        flex_shrink: 0.0,
                        ..default()
                    };
                    line.spawn(label).with_children(|label| {
                        label.spawn(words(pages, 13.0, TEXT));
                    });
                }
            });
    });
}
