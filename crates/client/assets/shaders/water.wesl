// 수면의 셰이더입니다. 표준 재질의 빛 계산을 그대로 쓰고, 그 앞에서 물결의 법선과 물의 색을 정합니다.
// 물결은 방향과 길이가 다른 사인파 여섯 개의 합입니다. 섬의 물가와 물마루에는 물거품이 생깁니다.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::globals,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Water {
    // 깊은 물의 색, 얕은 물의 색, 물거품의 색입니다.
    deep: vec4<f32>,
    shallow: vec4<f32>,
    foam: vec4<f32>,
    // x는 섬의 수입니다.
    count: vec4<f32>,
    // 섬마다 가운데의 x와 z, 반지름입니다.
    islands: array<vec4<f32>, 32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> water: Water;

// 한 방향으로 가는 물결 하나의 높이의 기울기입니다. `wave`는 방향(x, z), 물결의 길이, 높이입니다.
fn slope(at: vec2<f32>, wave: vec4<f32>, speed: f32, time: f32) -> vec3<f32> {
    let along = normalize(wave.xy);
    let turns = 6.2831853 / wave.z;
    let phase = dot(along, at) * turns + time * speed;
    let steep = cos(phase) * wave.w * turns;
    return vec3<f32>(along.x * steep, sin(phase) * wave.w, along.y * steep);
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

// 부드럽게 이어지는 무늬입니다. 값은 0 이상 1 이하입니다.
fn noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let within = fract(p);
    let ease = within * within * (3.0 - 2.0 * within);
    let low = mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), ease.x);
    let high = mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), ease.x);
    return mix(low, high, ease.y);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let at = in.world_position.xz;
    let time = globals.time;

    var sum = vec3<f32>(0.0);
    sum += slope(at, vec4<f32>(1.0, 0.3, 9.0, 0.11), 1.1, time);
    sum += slope(at, vec4<f32>(-0.4, 1.0, 6.5, 0.08), 1.4, time);
    sum += slope(at, vec4<f32>(0.7, -0.8, 3.7, 0.045), 1.9, time);
    sum += slope(at, vec4<f32>(-0.9, -0.35, 2.3, 0.03), 2.4, time);
    sum += slope(at, vec4<f32>(0.25, 1.0, 1.3, 0.016), 3.1, time);
    sum += slope(at, vec4<f32>(-1.0, 0.6, 0.8, 0.01), 3.8, time);
    let normal = normalize(vec3<f32>(-sum.x, 1.0, -sum.z));
    pbr_input.N = normal;

    // 섬의 물가까지의 거리입니다. 섬이 없으면 멉니다.
    var shore = 1000.0;
    let count = u32(water.count.x);
    for (var index = 0u; index < count; index += 1u) {
        let island = water.islands[index];
        shore = min(shore, distance(at, island.xy) - island.z);
    }

    // 물가에 가까울수록 얕은 물의 색입니다. 물결이 높은 곳도 조금 밝습니다.
    let drift = noise(at * 0.35 + vec2<f32>(time * 0.05, time * 0.03));
    let shallow = pow(clamp(1.0 - shore / 2.2, 0.0, 1.0), 1.6);
    let lift = clamp(sum.y * 2.2 + 0.5, 0.0, 1.0);
    var color = mix(water.deep.rgb, water.shallow.rgb, clamp(shallow * 0.8 + lift * 0.1 + drift * 0.06, 0.0, 1.0));

    // 물가로 밀려오는 물거품의 띠와, 물마루의 물거품입니다.
    let grain = noise(at * 3.1 + vec2<f32>(time * 0.3, -time * 0.2));
    let fleck = noise(at * 9.0 + vec2<f32>(-time * 0.5, time * 0.35));
    let rolling = sin(shore * 5.5 - time * 1.6) * 0.5 + 0.5;
    let band = smoothstep(0.55, 0.95, rolling * (0.6 + 0.4 * grain)) * clamp(1.0 - shore / 1.3, 0.0, 1.0);
    // 섬의 모형의 아래에 가려지는 안쪽에는 물거품을 그리지 않습니다.
    let edge = smoothstep(0.16, 0.0, shore) * smoothstep(-0.45, -0.1, shore) * (0.6 + 0.4 * grain);
    let crest = smoothstep(0.84, 1.0, lift) * smoothstep(0.5, 0.8, grain) * smoothstep(0.45, 0.75, fleck) * 0.4;
    let white = clamp(max(max(band, edge), crest), 0.0, 1.0);
    color = mix(color, water.foam.rgb, white);

    pbr_input.material.base_color = vec4<f32>(color, 1.0);
    // 물거품은 빛을 고르게 흩고, 물은 해를 비춥니다.
    pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.9, white);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
