//! 화면을 보는 방법 가운데 Bevy가 필요 없는 계산입니다. 카메라가 보는 점과, 미니맵의 좌표입니다.
//!
//! 카메라는 처음에 내 배를 따라갑니다. 플레이어가 화면을 옮기면 따라가기를 멈추고, 다시 따라가게 하면 내 배로 돌아옵니다.
//! 미니맵은 창의 오른쪽 아래에 있고, 맵 전체를 타일마다 같은 수의 픽셀로 보여 줍니다.

use warship_rules::Vec2;

/// 카메라 거리의 배율이 1일 때 화면을 옮기는 속도(1초에 가는 타일의 수)입니다.
const PAN_SPEED: f32 = 24.0;
/// 카메라 거리의 배율의 범위입니다.
const ZOOM_RANGE: (f32, f32) = (0.4, 2.5);
/// 픽셀로 알려 주는 휠에서, 마우스 휠 한 칸에 해당하는 픽셀 수입니다.
const WHEEL_PIXELS_PER_STEP: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraRig {
    /// 카메라가 보는 수면 위의 점(타일 좌표)입니다.
    pub focus: Vec2,
    /// 카메라 거리의 배율입니다.
    pub zoom: f32,
    /// 내 배를 따라가는지입니다.
    pub following: bool,
}

impl CameraRig {
    /// `focus`를 보면서 내 배를 따라가는 카메라입니다.
    pub fn new(focus: Vec2) -> CameraRig {
        CameraRig {
            focus,
            zoom: 1.0,
            following: true,
        }
    }

    /// 화면을 `direction` 쪽으로 `secs`초만큼 옮깁니다. x는 동쪽, y는 북쪽입니다. 방향이 없으면 아무 일도 하지 않습니다.
    /// 화면을 옮기면 내 배를 따라가기를 멈춥니다. 멀리서 볼수록 빨리 옮기고, 보는 점은 맵을 벗어나지 않습니다.
    pub fn pan(&mut self, direction: Vec2, secs: f32, map: Vec2) {
        if direction == Vec2::default() {
            return;
        }
        let moved = self.focus + direction * (PAN_SPEED * self.zoom * secs);
        self.look_at(moved, map);
    }

    /// 보는 점을 `point`로 옮기고 내 배를 따라가기를 멈춥니다. 맵 밖의 점은 맵 안으로 옮깁니다.
    pub fn look_at(&mut self, point: Vec2, map: Vec2) {
        self.following = false;
        self.focus = Vec2::new(point.x.clamp(0.0, map.x), point.y.clamp(0.0, map.y));
    }

    /// 내 배를 따라가는 동안에는 보는 점을 내 배의 자리로 옮깁니다. 내 배가 화면에 없으면 그대로입니다.
    pub fn track(&mut self, ship: Option<Vec2>) {
        if let (true, Some(ship)) = (self.following, ship) {
            self.focus = ship;
        }
    }

    /// 마우스 휠을 `wheel`칸 돌린 만큼 거리를 바꿉니다. 위로 돌리면 가까워집니다.
    pub fn zoom_by(&mut self, wheel: f32) {
        let (near, far) = ZOOM_RANGE;
        self.zoom = (self.zoom * (1.0 - wheel.clamp(-3.0, 3.0) * 0.1)).clamp(near, far);
    }

    /// 휠을 픽셀 단위로 알려 주는 환경(브라우저, 트랙패드)에서 `pixels`만큼 돌린 거리를 바꿉니다.
    pub fn zoom_by_pixels(&mut self, pixels: f32) {
        self.zoom_by(pixels / WHEEL_PIXELS_PER_STEP);
    }
}

/// 창 안에서 미니맵이 차지하는 자리입니다. 단위는 창의 픽셀이고, 왼쪽 위가 (0, 0)입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Minimap {
    pub left: f32,
    pub top: f32,
    /// 맵의 크기(타일)입니다.
    pub map: Vec2,
}

impl Minimap {
    /// 타일 하나의 한 변의 길이(픽셀)입니다.
    pub const PX_PER_TILE: f32 = 2.0;
    /// 창의 오른쪽과 아래쪽 가장자리에서 떨어진 거리(픽셀)입니다.
    pub const MARGIN: f32 = 10.0;

    /// `window` 크기의 창의 오른쪽 아래에 놓인 미니맵입니다.
    pub fn in_window(window: (f32, f32), map: Vec2) -> Minimap {
        let (width, height) = (map.x * Self::PX_PER_TILE, map.y * Self::PX_PER_TILE);
        Minimap {
            left: window.0 - Self::MARGIN - width,
            top: window.1 - Self::MARGIN - height,
            map,
        }
    }

    /// 미니맵의 크기(픽셀)입니다.
    pub fn size(&self) -> (f32, f32) {
        (
            self.map.x * Self::PX_PER_TILE,
            self.map.y * Self::PX_PER_TILE,
        )
    }

    /// 창의 `cursor` 자리가 미니맵 위이면, 그 자리가 가리키는 타일 좌표입니다. 미니맵의 위쪽이 북쪽입니다.
    pub fn tile_at(&self, cursor: (f32, f32)) -> Option<Vec2> {
        let (x, y) = (cursor.0 - self.left, cursor.1 - self.top);
        let (width, height) = self.size();
        let inside = (0.0..=width).contains(&x) && (0.0..=height).contains(&y);
        inside.then(|| Vec2::new(x / Self::PX_PER_TILE, self.map.y - y / Self::PX_PER_TILE))
    }

    /// 타일 좌표의 점이 미니맵의 왼쪽 위에서 얼마나 떨어져 있는지(픽셀)입니다.
    pub fn dot(&self, tile: Vec2) -> (f32, f32) {
        (
            tile.x * Self::PX_PER_TILE,
            (self.map.y - tile.y) * Self::PX_PER_TILE,
        )
    }
}

/// 창의 왼쪽 위에 놓이는 상점 창의 자리(픽셀)입니다. 위에서부터 탭 줄, 열린 탭의 줄(여러 열), 커서 아래의 줄을 설명하는 줄입니다.
/// 이 내용의 둘레에 테두리의 자리가 있습니다.
/// 탭이 많아서 한 줄에 놓으면 탭의 이름이 잘릴 때에는 탭을 여러 줄에 고르게 나누어 놓습니다.
/// 탭의 너비, 줄의 높이, 열의 너비가 모두 같아서, 커서의 자리로 탭과 줄을 찾습니다. 줄은 첫 열을 위에서부터 채우고 다음 열로 이어집니다.
/// 줄이 창의 높이에 다 들어가지 않으면 쪽으로 나누고, 한 번에 한 쪽만 보여 줍니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShopWindow {
    pub left: f32,
    pub top: f32,
    pub tabs: usize,
    /// 열린 탭의 줄의 수입니다.
    pub rows: usize,
    pub columns: usize,
    /// 열 하나에 놓이는 줄의 수입니다.
    pub lines: usize,
    /// 지금 보여 주는 쪽의 번호입니다. 첫 쪽이 0입니다.
    pub page: usize,
    /// 설명의 줄의 수입니다. 열린 탭에서 설명이 가장 긴 줄에 맞춥니다.
    pub footer_lines: usize,
}

impl ShopWindow {
    /// 열 하나의 너비입니다.
    pub const COLUMN: f32 = 350.0;
    /// 탭 줄 하나의 높이입니다.
    pub const TAB: f32 = 28.0;
    /// 탭 하나의 너비의 하한입니다. 한 줄에 놓은 탭이 이보다 좁아지면 탭의 줄을 늘립니다.
    pub const TAB_MIN: f32 = 84.0;
    /// 줄 하나의 높이입니다. 아이콘과 두 줄의 글자가 들어갑니다.
    pub const ROW: f32 = 40.0;
    /// 설명의 줄 하나의 높이입니다.
    pub const FOOTER_LINE: f32 = 18.0;
    /// 설명의 위아래의 여백을 합한 높이입니다.
    pub const FOOTER_PAD: f32 = 6.0;
    /// 상점 창의 가장자리와 내용 사이의 간격입니다. 패널의 바탕 그림의 테두리가 이 자리에 보입니다.
    pub const FRAME: f32 = 8.0;
    /// 창의 왼쪽 가장자리와 상점 창 사이의 간격입니다.
    pub const MARGIN: f32 = 10.0;
    /// 창의 위쪽 가장자리와 상점 창 사이의 간격입니다. 맨 위의 상태 막대와 안내 줄을 가리지 않습니다.
    pub const TOP: f32 = 60.0;
    /// 열의 수의 한도입니다.
    pub const MAX_COLUMNS: usize = 3;

    /// 너비와 높이가 `window`인 창에서, 탭이 `tabs`개이고 열린 탭의 줄이 `rows`개이고 설명이 `footer_lines`줄인 상점 창의 자리입니다.
    /// 창의 너비에 들어가는 만큼만 열을 놓습니다. 보통은 두 열이고, 두 열로는 아래쪽의 칸 줄을 가릴 때 열을 늘립니다.
    /// 가장 많은 열로도 가리면 칸 줄의 위까지 들어가는 줄만 놓고 나머지는 다음 쪽으로 넘깁니다. `page`가 마지막 쪽을 넘으면 마지막 쪽입니다.
    pub fn in_window(
        window: (f32, f32),
        tabs: usize,
        rows: usize,
        footer_lines: usize,
        page: usize,
    ) -> ShopWindow {
        let room = (window.0 - (Self::MARGIN + Self::FRAME) * 2.0) / Self::COLUMN;
        let widest = (room as usize).clamp(1, Self::MAX_COLUMNS);
        let with = |columns: usize, lines: usize| ShopWindow {
            left: Self::MARGIN,
            top: Self::TOP,
            tabs,
            rows,
            columns,
            lines,
            page: 0,
            footer_lines,
        };
        let floor = window.1 - MountBar::LIFT;
        let fitting = (widest.min(2)..=widest)
            .map(|columns| with(columns, rows.div_ceil(columns)))
            .find(|shop| shop.top + shop.height() <= floor);
        fitting.unwrap_or_else(|| {
            let fixed = with(widest, 0);
            let room = floor - fixed.top - fixed.height();
            let lines = ((room / Self::ROW) as usize).max(1);
            let paged = with(widest, lines);
            ShopWindow {
                page: page.min(paged.pages() - 1),
                ..paged
            }
        })
    }

    /// 쪽의 수입니다. 줄이 없어도 한 쪽입니다.
    pub fn pages(&self) -> usize {
        self.rows.div_ceil(self.lines * self.columns).max(1)
    }

    /// 지금 쪽에 보이는 줄의 번호입니다.
    pub fn shown(&self) -> std::ops::Range<usize> {
        let first = self.page * self.lines * self.columns;
        first..self.rows.min(first + self.lines * self.columns)
    }

    /// 테두리의 자리를 뺀 내용의 너비입니다.
    fn inner_width(&self) -> f32 {
        Self::COLUMN * self.columns as f32
    }

    pub fn width(&self) -> f32 {
        self.inner_width() + Self::FRAME * 2.0
    }

    /// 탭 줄, 줄, 설명 줄을 합한 내용의 높이입니다.
    fn inner_height(&self) -> f32 {
        self.tabs_height() + self.lines as f32 * Self::ROW + self.footer_height()
    }

    /// 탭 줄 하나에 놓이는 탭의 수입니다. 탭의 줄마다 탭의 수가 고르게 됩니다.
    fn tabs_per_line(&self) -> usize {
        let tabs = self.tabs.max(1);
        let most = ((self.inner_width() / Self::TAB_MIN) as usize).max(1);
        tabs.div_ceil(tabs.div_ceil(most))
    }

    /// 탭 줄을 모두 합한 높이입니다.
    pub fn tabs_height(&self) -> f32 {
        Self::TAB * self.tabs.max(1).div_ceil(self.tabs_per_line()) as f32
    }

    /// 설명의 높이입니다. 설명이 없어도 한 줄의 자리를 둡니다.
    pub fn footer_height(&self) -> f32 {
        Self::FOOTER_PAD + self.footer_lines.max(1) as f32 * Self::FOOTER_LINE
    }

    pub fn height(&self) -> f32 {
        self.inner_height() + Self::FRAME * 2.0
    }

    pub fn tab_width(&self) -> f32 {
        self.inner_width() / self.tabs_per_line() as f32
    }

    /// `index`번 탭이 상점 창의 왼쪽 위에서 얼마나 떨어져 있는지입니다.
    pub fn tab_place(&self, index: usize) -> (f32, f32) {
        let (line, column) = (index / self.tabs_per_line(), index % self.tabs_per_line());
        (
            Self::FRAME + column as f32 * self.tab_width(),
            Self::FRAME + line as f32 * Self::TAB,
        )
    }

    /// 지금 쪽에 보이는 `index`번 줄이 상점 창의 왼쪽 위에서 얼마나 떨어져 있는지입니다.
    pub fn place(&self, index: usize) -> (f32, f32) {
        let lines = self.lines.max(1);
        let index = index.saturating_sub(self.shown().start);
        let (column, line) = (index / lines, index % lines);
        (
            Self::FRAME + column as f32 * Self::COLUMN,
            Self::FRAME + self.tabs_height() + line as f32 * Self::ROW,
        )
    }

    /// 설명 줄이 상점 창의 왼쪽 위에서 얼마나 떨어져 있는지입니다.
    pub fn footer(&self) -> (f32, f32) {
        (
            Self::FRAME,
            Self::FRAME + self.tabs_height() + self.lines as f32 * Self::ROW,
        )
    }

    /// 창의 `cursor` 자리가 상점 창 위인지입니다.
    pub fn covers(&self, cursor: (f32, f32)) -> bool {
        let (x, y) = (cursor.0 - self.left, cursor.1 - self.top);
        (0.0..self.width()).contains(&x) && (0.0..self.height()).contains(&y)
    }

    /// 창의 `cursor` 자리가 상점 창의 내용 위이면, 내용의 왼쪽 위에서 잰 자리입니다.
    fn inside(&self, cursor: (f32, f32)) -> Option<(f32, f32)> {
        let x = cursor.0 - self.left - Self::FRAME;
        let y = cursor.1 - self.top - Self::FRAME;
        let inside =
            (0.0..self.inner_width()).contains(&x) && (0.0..self.inner_height()).contains(&y);
        inside.then_some((x, y))
    }

    /// 창의 `cursor` 자리에 탭이 있으면 그 탭의 번호입니다.
    pub fn tab_at(&self, cursor: (f32, f32)) -> Option<usize> {
        let (x, y) = self.inside(cursor)?;
        let per_line = self.tabs_per_line();
        let column = ((x / self.tab_width()) as usize).min(per_line - 1);
        let index = (y / Self::TAB) as usize * per_line + column;
        (y < self.tabs_height() && index < self.tabs).then_some(index)
    }

    /// 창의 `cursor` 자리에 열린 탭의 줄이 있으면 그 줄의 번호입니다.
    pub fn row_at(&self, cursor: (f32, f32)) -> Option<usize> {
        let (x, y) = self.inside(cursor)?;
        let y = y - self.tabs_height();
        if y < 0.0 {
            return None;
        }
        let (column, line) = ((x / Self::COLUMN) as usize, (y / Self::ROW) as usize);
        let index = self.shown().start + column * self.lines + line;
        (line < self.lines && index < self.rows).then_some(index)
    }
}

/// 화면의 왼쪽 아래, 내 배 패널의 위에 놓이는 칸 줄의 자리(픽셀)입니다. 칸은 왼쪽부터 차례로 놓입니다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MountBar {
    pub left: f32,
    pub top: f32,
    pub slots: usize,
}

impl MountBar {
    /// 칸 하나의 너비와 높이입니다.
    pub const SLOT: (f32, f32) = (120.0, 34.0);
    /// 칸과 칸 사이의 간격입니다.
    pub const GAP: f32 = 4.0;
    /// 창의 왼쪽 가장자리와 칸 줄 사이의 간격입니다.
    pub const MARGIN: f32 = 10.0;
    /// 창의 아래쪽 가장자리에서 칸 줄의 위쪽까지의 거리입니다. 그 아래에 내 배 패널이 있습니다.
    pub const LIFT: f32 = 166.0;

    /// 높이가 `window_height`인 창에서, 칸이 `slots`개인 칸 줄의 자리입니다.
    pub fn in_window(window_height: f32, slots: usize) -> MountBar {
        MountBar {
            left: Self::MARGIN,
            top: window_height - Self::LIFT,
            slots,
        }
    }

    pub fn width(&self) -> f32 {
        self.slots as f32 * (Self::SLOT.0 + Self::GAP) - Self::GAP
    }

    /// `slot`번 칸이 칸 줄의 왼쪽에서 얼마나 떨어져 있는지입니다.
    pub fn place(&self, slot: usize) -> f32 {
        slot as f32 * (Self::SLOT.0 + Self::GAP)
    }

    /// 창의 `cursor` 자리에 칸이 있으면 그 칸의 번호입니다. 칸과 칸 사이의 간격은 칸이 아닙니다.
    pub fn slot_at(&self, cursor: (f32, f32)) -> Option<usize> {
        let (x, y) = (cursor.0 - self.left, cursor.1 - self.top);
        if x < 0.0 || !(0.0..Self::SLOT.1).contains(&y) {
            return None;
        }
        let pitch = Self::SLOT.0 + Self::GAP;
        let slot = (x / pitch) as usize;
        (slot < self.slots && x - slot as f32 * pitch < Self::SLOT.0).then_some(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAP: Vec2 = Vec2::new(64.0, 48.0);

    #[test]
    fn the_camera_follows_my_ship_until_the_player_moves_the_view() {
        let mut rig = CameraRig::new(Vec2::new(32.0, 24.0));
        rig.track(Some(Vec2::new(7.0, 24.0)));
        assert_eq!(rig.focus, Vec2::new(7.0, 24.0));
        rig.track(None);
        assert_eq!(
            rig.focus,
            Vec2::new(7.0, 24.0),
            "my ship is not on the screen"
        );

        rig.pan(Vec2::new(1.0, 0.0), 0.5, MAP);
        assert_eq!(rig.focus, Vec2::new(19.0, 24.0), "24 tiles a second");
        rig.track(Some(Vec2::new(8.0, 24.0)));
        assert_eq!(
            rig.focus,
            Vec2::new(19.0, 24.0),
            "the view stays where it was put"
        );

        rig.following = true;
        rig.track(Some(Vec2::new(8.0, 24.0)));
        assert_eq!(rig.focus, Vec2::new(8.0, 24.0));
    }

    #[test]
    fn a_pan_without_a_direction_keeps_following_and_the_view_stays_on_the_map() {
        let mut rig = CameraRig::new(Vec2::new(2.0, 2.0));
        rig.pan(Vec2::default(), 1.0, MAP);
        assert!(rig.following);

        rig.pan(Vec2::new(-1.0, 1.0), 10.0, MAP);
        assert_eq!(rig.focus, Vec2::new(0.0, 48.0));
        rig.look_at(Vec2::new(500.0, -3.0), MAP);
        assert_eq!(rig.focus, Vec2::new(64.0, 0.0));
    }

    #[test]
    fn the_wheel_changes_the_distance_within_its_range_and_a_far_view_pans_faster() {
        let mut rig = CameraRig::new(Vec2::default());
        rig.zoom_by(1.0);
        assert!((rig.zoom - 0.9).abs() < 1e-6, "one step closer");
        for _ in 0..100 {
            rig.zoom_by(-3.0);
        }
        assert_eq!(rig.zoom, 2.5);

        rig.pan(Vec2::new(1.0, 0.0), 0.5, MAP);
        assert_eq!(rig.focus.x, 30.0);
    }

    #[test]
    fn a_wheel_reported_in_pixels_moves_one_step_for_each_hundred_pixels() {
        let mut rig = CameraRig::new(Vec2::default());
        rig.zoom_by_pixels(100.0);
        assert!((rig.zoom - 0.9).abs() < 1e-6, "one notch of a mouse wheel");

        let mut rig = CameraRig::new(Vec2::default());
        rig.zoom_by_pixels(10.0);
        assert!(
            (rig.zoom - 0.99).abs() < 1e-6,
            "one small move of a trackpad"
        );
    }

    #[test]
    fn the_minimap_sits_in_the_lower_right_corner_with_north_at_its_top() {
        let minimap = Minimap::in_window((1000.0, 700.0), MAP);
        assert_eq!(minimap.size(), (128.0, 96.0));
        assert_eq!((minimap.left, minimap.top), (862.0, 594.0));

        // 미니맵의 왼쪽 위는 맵의 북서쪽 끝이고, 오른쪽 아래는 남동쪽 끝입니다.
        assert_eq!(minimap.tile_at((862.0, 594.0)), Some(Vec2::new(0.0, 48.0)));
        assert_eq!(minimap.tile_at((990.0, 690.0)), Some(Vec2::new(64.0, 0.0)));
        assert_eq!(minimap.tile_at((861.0, 600.0)), None);
        assert_eq!(minimap.tile_at((900.0, 691.0)), None);
    }

    #[test]
    fn a_dot_on_the_minimap_points_back_at_its_tile() {
        let minimap = Minimap::in_window((1000.0, 700.0), MAP);
        let tile = Vec2::new(20.0, 36.0);

        let (x, y) = minimap.dot(tile);

        assert_eq!((x, y), (40.0, 24.0));
        let cursor = (minimap.left + x, minimap.top + y);
        assert_eq!(minimap.tile_at(cursor), Some(tile));
    }

    #[test]
    fn many_tabs_take_more_lines_so_that_each_tab_keeps_its_width() {
        // 내용의 너비 700에 탭 13개를 한 줄에 놓으면 탭 하나가 54입니다. 두 줄에 일곱 개씩 놓습니다.
        let shop = ShopWindow::in_window((1000.0, 700.0), 13, 5, 1, 0);
        assert_eq!(shop.tab_width(), 100.0);
        assert_eq!(shop.tabs_height(), 56.0);
        assert_eq!(shop.tab_place(6), (608.0, 8.0));
        assert_eq!(shop.tab_place(7), (8.0, 36.0));
        assert_eq!(shop.tab_place(12), (508.0, 36.0));
        assert_eq!(shop.place(0), (8.0, 64.0));

        assert_eq!(shop.tab_at((18.0, 68.0)), Some(0));
        assert_eq!(shop.tab_at((18.0, 96.0)), Some(7));
        assert_eq!(shop.tab_at((528.0, 96.0)), Some(12));
        assert_eq!(shop.tab_at((628.0, 96.0)), None, "the last line is short");
        assert_eq!(shop.row_at((18.0, 96.0)), None, "the second line of tabs");
        assert_eq!(shop.row_at((18.0, 124.0)), Some(0));
    }

    #[test]
    fn the_shop_window_has_tabs_two_columns_and_finds_what_is_under_the_cursor() {
        // 탭이 넷이고, 열린 탭의 다섯 줄이 첫 열에 셋, 둘째 열에 둘 놓입니다. 내용은 테두리의 자리(8)만큼 안쪽에 있습니다.
        let shop = ShopWindow::in_window((1000.0, 700.0), 4, 5, 1, 0);
        assert_eq!((shop.left, shop.top), (10.0, 60.0));
        assert_eq!((shop.width(), shop.height()), (716.0, 188.0));
        assert_eq!(shop.tab_width(), 175.0);
        assert_eq!(shop.tab_place(0), (8.0, 8.0));
        assert_eq!(shop.tab_place(3), (533.0, 8.0));
        assert_eq!(shop.place(0), (8.0, 36.0));
        assert_eq!(shop.place(2), (8.0, 116.0));
        assert_eq!(shop.place(4), (358.0, 76.0));
        assert_eq!(shop.footer(), (8.0, 156.0));

        assert_eq!(shop.tab_at((18.0, 68.0)), Some(0));
        assert_eq!(shop.tab_at((193.0, 95.0)), Some(1));
        assert_eq!(shop.tab_at((717.0, 78.0)), Some(3));
        assert_eq!(shop.tab_at((208.0, 96.0)), None, "the rows");
        assert_eq!(shop.tab_at((17.0, 70.0)), None, "the frame");
        assert_eq!(shop.tab_at((100.0, 67.0)), None, "the frame");

        assert_eq!(shop.row_at((18.0, 96.0)), Some(0));
        assert_eq!(shop.row_at((367.0, 135.0)), Some(0));
        assert_eq!(shop.row_at((208.0, 136.0)), Some(1));
        assert_eq!(shop.row_at((368.0, 96.0)), Some(3), "the second column");
        assert_eq!(shop.row_at((508.0, 175.0)), Some(4));
        assert_eq!(shop.row_at((508.0, 176.0)), None, "the short column ends");
        assert_eq!(shop.row_at((208.0, 216.0)), None, "the detail line");
        assert_eq!(shop.row_at((208.0, 78.0)), None, "the tabs");
        assert_eq!(shop.row_at((718.0, 100.0)), None, "the frame");

        assert!(shop.covers((200.0, 247.0)));
        assert!(!shop.covers((200.0, 248.0)));
        assert!(
            shop.covers((725.0, 100.0)),
            "the frame is a part of the window"
        );
        assert!(!shop.covers((726.0, 100.0)));
        assert!(!shop.covers((9.0, 100.0)));
        assert!(!shop.covers((200.0, 59.0)));
    }

    #[test]
    fn a_long_tab_gets_a_third_column_when_two_would_cover_the_mounts_and_the_window_is_wide() {
        // 높이 753의 창에서 칸 줄의 위쪽은 587입니다. 25줄을 두 열로 놓으면 상점 창의 아래쪽이 648입니다.
        let shop = ShopWindow::in_window((1200.0, 753.0), 7, 25, 1, 0);
        assert_eq!(shop.columns, 3);
        assert_eq!(shop.height(), 28.0 + 9.0 * 40.0 + 24.0 + 16.0);
        assert_eq!(shop.place(9), (8.0 + 350.0, 8.0 + 28.0));
        assert_eq!(
            shop.row_at((10.0 + 8.0 + 700.0 + 5.0, 60.0 + 8.0 + 28.0 + 5.0)),
            Some(18)
        );

        assert_eq!(
            ShopWindow::in_window((1200.0, 753.0), 7, 20, 1, 0).columns,
            2
        );
    }

    #[test]
    fn a_tab_that_does_not_fit_is_split_into_pages() {
        // 너비 1085의 창에는 두 열만 들어갑니다. 칸 줄의 위(587)까지 열마다 11줄이 들어가므로 25줄은 두 쪽입니다.
        let shop = ShopWindow::in_window((1085.0, 753.0), 7, 25, 1, 0);
        assert_eq!((shop.columns, shop.lines, shop.pages()), (2, 11, 2));
        assert_eq!(shop.shown(), 0..22);
        assert!(shop.top + shop.height() <= 587.0);
        assert_eq!(
            shop.row_at((10.0 + 8.0 + 5.0, 60.0 + 8.0 + 28.0 + 5.0)),
            Some(0)
        );

        let next = ShopWindow::in_window((1085.0, 753.0), 7, 25, 1, 1);
        assert_eq!(next.shown(), 22..25);
        assert_eq!(next.place(22), (8.0, 8.0 + 28.0));
        assert_eq!(
            next.row_at((10.0 + 8.0 + 5.0, 60.0 + 8.0 + 28.0 + 5.0)),
            Some(22)
        );
        assert_eq!(
            next.row_at((10.0 + 8.0 + 5.0, 60.0 + 8.0 + 28.0 + 3.0 * 40.0 + 5.0)),
            None,
            "the last page ends after three rows"
        );
        // 마지막 쪽을 넘는 번호는 마지막 쪽입니다.
        assert_eq!(ShopWindow::in_window((1085.0, 753.0), 7, 25, 1, 9).page, 1);
    }

    #[test]
    fn a_narrow_window_gets_the_shop_in_one_column() {
        assert_eq!(ShopWindow::in_window((736.0, 700.0), 4, 5, 1, 0).columns, 2);

        let shop = ShopWindow::in_window((735.0, 700.0), 4, 5, 1, 0);
        assert_eq!(shop.columns, 1);
        assert_eq!((shop.width(), shop.height()), (366.0, 268.0));
        assert_eq!(shop.place(4), (8.0, 196.0));
        assert_eq!(shop.row_at((200.0, 68.0 + 28.0 + 4.0 * 40.0)), Some(4));
        assert!(!shop.covers((376.0, 100.0)), "there is no second column");
    }

    #[test]
    fn the_mount_row_sits_above_the_ship_panel_and_finds_the_slot_under_the_cursor() {
        let bar = MountBar::in_window(736.0, 3);
        assert_eq!((bar.left, bar.top, bar.width()), (10.0, 570.0, 368.0));
        assert_eq!(bar.place(2), 248.0);

        assert_eq!(bar.slot_at((10.0, 570.0)), Some(0));
        assert_eq!(bar.slot_at((129.0, 603.0)), Some(0));
        assert_eq!(bar.slot_at((131.0, 580.0)), None, "the gap");
        assert_eq!(bar.slot_at((134.0, 580.0)), Some(1));
        assert_eq!(bar.slot_at((377.0, 580.0)), Some(2));
        assert_eq!(bar.slot_at((400.0, 580.0)), None, "past the last slot");
        assert_eq!(bar.slot_at((50.0, 604.0)), None);
        assert_eq!(bar.slot_at((50.0, 569.0)), None);
        assert_eq!(bar.slot_at((9.0, 580.0)), None);
    }
}
