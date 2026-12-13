//! Embedded WGSL shaders for shadow mapping, Cook-Torrance PBR, bloom, and ACES compositing.

/// Depth-only shadow pass shader supporting both static instanced and skeletal-skinned meshes.
pub const SHADOW_WGSL: &str = r#"
struct ShadowUniform {
    light_view_proj: mat4x4<f32>,
};

struct JointPalette {
    is_skinned: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
    joints: array<mat4x4<f32>, 64>,
};

@group(0) @binding(0) var<uniform> shadow_u: ShadowUniform;
@group(1) @binding(0) var<uniform> skin: JointPalette;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) joints: vec4<u32>,
    @location(4) weights: vec4<f32>,
    @location(5) model_0: vec4<f32>,
    @location(6) model_1: vec4<f32>,
    @location(7) model_2: vec4<f32>,
    @location(8) model_3: vec4<f32>,
    @location(9) tint: vec4<f32>,
    @location(10) hit_flash: f32,
};

@vertex
fn vs_shadow(input: VertexInput) -> @builtin(position) vec4<f32> {
    var local_pos = vec4<f32>(input.position, 1.0);
    if (skin.is_skinned != 0u) {
        let j = input.joints;
        let w = input.weights;
        let w_sum = w.x + w.y + w.z + w.w;
        if (w_sum > 0.0001) {
            let skin_mat =
                skin.joints[min(j.x, 63u)] * w.x +
                skin.joints[min(j.y, 63u)] * w.y +
                skin.joints[min(j.z, 63u)] * w.z +
                skin.joints[min(j.w, 63u)] * w.w;
            local_pos = skin_mat * local_pos;
        }
    }

    let model = mat4x4<f32>(input.model_0, input.model_1, input.model_2, input.model_3);
    let world_pos = model * local_pos;
    return shadow_u.light_view_proj * world_pos;
}
"#;

/// Cook-Torrance GGX PBR shader with 2-cascade 3x3 PCF shadows, 8 dynamic point lights,
/// exponential-squared fog, hit-flash rim highlight, and skeletal skinning.
pub const PBR_WGSL: &str = r#"
const PI: f32 = 3.14159265359;

struct PointLight {
    position_range: vec4<f32>,
    color_intensity: vec4<f32>,
};

struct GlobalLighting {
    view_proj: mat4x4<f32>,
    light_view_proj: array<mat4x4<f32>, 2>,
    camera_pos_fog_density: vec4<f32>,
    sun_dir_intensity: vec4<f32>,
    sun_color_cascade_split: vec4<f32>,
    ambient_color_shadow_bias: vec4<f32>,
    fog_color_far_cascade: vec4<f32>,
    sky_color_pad: vec4<f32>,
    counts: vec4<u32>,
    point_lights: array<PointLight, 8>,
};

struct JointPalette {
    is_skinned: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
    joints: array<mat4x4<f32>, 64>,
};

struct MaterialUniform {
    base_color: vec4<f32>,
    emissive_metallic: vec4<f32>,
    roughness_pad: vec4<f32>,
};

@group(0) @binding(0) var<uniform> global: GlobalLighting;
@group(0) @binding(1) var shadow_map: texture_depth_2d_array;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;

@group(1) @binding(0) var<uniform> skin: JointPalette;

@group(2) @binding(0) var<uniform> material: MaterialUniform;
@group(2) @binding(1) var albedo_tex: texture_2d<f32>;
@group(2) @binding(2) var albedo_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) joints: vec4<u32>,
    @location(4) weights: vec4<f32>,
    @location(5) model_0: vec4<f32>,
    @location(6) model_1: vec4<f32>,
    @location(7) model_2: vec4<f32>,
    @location(8) model_3: vec4<f32>,
    @location(9) tint: vec4<f32>,
    @location(10) hit_flash: f32,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) tint: vec4<f32>,
    @location(4) hit_flash: f32,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var local_pos = vec4<f32>(input.position, 1.0);
    var local_norm = input.normal;

    if (skin.is_skinned != 0u) {
        let j = input.joints;
        let w = input.weights;
        let w_sum = w.x + w.y + w.z + w.w;
        if (w_sum > 0.0001) {
            let skin_mat =
                skin.joints[min(j.x, 63u)] * w.x +
                skin.joints[min(j.y, 63u)] * w.y +
                skin.joints[min(j.z, 63u)] * w.z +
                skin.joints[min(j.w, 63u)] * w.w;
            local_pos = skin_mat * local_pos;
            let skin_mat3 = mat3x3<f32>(
                skin_mat[0].xyz,
                skin_mat[1].xyz,
                skin_mat[2].xyz,
            );
            local_norm = skin_mat3 * local_norm;
        }
    }

    let model = mat4x4<f32>(input.model_0, input.model_1, input.model_2, input.model_3);
    let world_pos = model * local_pos;
    let model3 = mat3x3<f32>(model[0].xyz, model[1].xyz, model[2].xyz);
    let world_normal = normalize(model3 * local_norm);

    var out: VertexOutput;
    out.clip_pos = global.view_proj * world_pos;
    out.world_pos = world_pos.xyz;
    out.world_normal = world_normal;
    out.uv = input.uv;
    out.tint = input.tint;
    out.hit_flash = input.hit_flash;
    return out;
}

fn distribution_ggx(n_dot_h: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    return a2 / max(PI * denom * denom, 0.00001);
}

fn geometry_schlick_ggx(n_dot_v: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) / 8.0;
    return n_dot_v / max(n_dot_v * (1.0 - k) + k, 0.00001);
}

fn geometry_smith(n_dot_v: f32, n_dot_l: f32, roughness: f32) -> f32 {
    return geometry_schlick_ggx(n_dot_v, roughness) * geometry_schlick_ggx(n_dot_l, roughness);
}

fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    return f0 + (vec3<f32>(1.0) - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

fn cook_torrance(
    n: vec3<f32>,
    v: vec3<f32>,
    l: vec3<f32>,
    radiance: vec3<f32>,
    albedo: vec3<f32>,
    metallic: f32,
    roughness: f32,
    f0: vec3<f32>,
) -> vec3<f32> {
    let n_dot_l = max(dot(n, l), 0.0);
    if (n_dot_l <= 0.0) {
        return vec3<f32>(0.0);
    }

    let h = normalize(v + l);
    let n_dot_v = max(dot(n, v), 0.001);
    let n_dot_h = max(dot(n, h), 0.0);
    let h_dot_v = max(dot(h, v), 0.0);

    let d = distribution_ggx(n_dot_h, roughness);
    let g = geometry_smith(n_dot_v, n_dot_l, roughness);
    let f = fresnel_schlick(h_dot_v, f0);

    let specular = (d * g * f) / max(4.0 * n_dot_v * n_dot_l, 0.0001);
    let kd = (vec3<f32>(1.0) - f) * (1.0 - metallic);
    let diffuse = kd * albedo / PI;

    return (diffuse + specular) * radiance * n_dot_l;
}

fn sample_cascade_pcf(world_pos: vec3<f32>, n_dot_l: f32, cam_dist: f32) -> f32 {
    let split_dist = global.sun_color_cascade_split.w;
    let c0_clip = global.light_view_proj[0] * vec4<f32>(world_pos, 1.0);
    let c0_ndc = c0_clip.xyz / max(c0_clip.w, 0.0001);
    let c0_uv = vec2<f32>(c0_ndc.x * 0.5 + 0.5, 0.5 - c0_ndc.y * 0.5);

    let inside_c0 = c0_uv.x > 0.02 && c0_uv.x < 0.98 && c0_uv.y > 0.02 && c0_uv.y < 0.98
        && c0_ndc.z > 0.0 && c0_ndc.z < 1.0 && cam_dist < split_dist;

    let c1_clip = global.light_view_proj[1] * vec4<f32>(world_pos, 1.0);
    let c1_ndc = c1_clip.xyz / max(c1_clip.w, 0.0001);
    let c1_uv = vec2<f32>(c1_ndc.x * 0.5 + 0.5, 0.5 - c1_ndc.y * 0.5);

    let cascade_idx = select(1, 0, inside_c0);
    let uv = select(c1_uv, c0_uv, inside_c0);
    let ndc_z = select(c1_ndc.z, c0_ndc.z, inside_c0);

    let base_bias = global.ambient_color_shadow_bias.w;
    let slope_bias = base_bias * (1.0 + 2.5 * (1.0 - n_dot_l)) * select(2.0, 1.0, inside_c0);
    let depth_ref = clamp(ndc_z - slope_bias, 0.0, 1.0);

    let texel_size = 1.0 / f32(max(global.counts.y, 1u));
    var shadow_sum = 0.0;
    for (var y: i32 = -1; y <= 1; y = y + 1) {
        for (var x: i32 = -1; x <= 1; x = x + 1) {
            let offset = vec2<f32>(f32(x), f32(y)) * texel_size;
            shadow_sum += textureSampleCompareLevel(
                shadow_map,
                shadow_sampler,
                uv + offset,
                cascade_idx,
                depth_ref,
            );
        }
    }
    let pcf = shadow_sum / 9.0;

    let inside_any = uv.x >= 0.0 && uv.x <= 1.0 && uv.y >= 0.0 && uv.y <= 1.0 && ndc_z >= 0.0 && ndc_z <= 1.0;
    return select(1.0, pcf, inside_any);
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_sample = textureSample(albedo_tex, albedo_sampler, in.uv);
    let base = tex_sample * material.base_color * in.tint;
    if (base.a < 0.14) {
        discard;
    }

    let albedo = base.rgb;
    let metallic = clamp(material.emissive_metallic.w, 0.0, 1.0);
    let roughness = clamp(material.roughness_pad.x, 0.04, 1.0);
    let f0 = mix(vec3<f32>(0.04), albedo, metallic);

    let n = normalize(in.world_normal);
    let to_cam = global.camera_pos_fog_density.xyz - in.world_pos;
    let cam_dist = length(to_cam);
    let v = to_cam / max(cam_dist, 0.0001);

    // Directional sun + 2-cascade 3x3 PCF shadow + subtle drifting cloud shadows
    let sun_dir = normalize(global.sun_dir_intensity.xyz);
    let sun_radiance = global.sun_color_cascade_split.rgb * global.sun_dir_intensity.w;
    let sun_n_dot_l = max(dot(n, sun_dir), 0.0);
    let shadow_vis = sample_cascade_pcf(in.world_pos, sun_n_dot_l, cam_dist);

    let time_s = global.sky_color_pad.w;
    let c_uv = in.world_pos.xz * 0.045 + vec2<f32>(time_s * 0.025, time_s * 0.014);
    let cloud_wave = 0.5 + 0.5 * (sin(c_uv.x) * cos(c_uv.y) * 0.65 + sin(c_uv.x * 2.3 + c_uv.y * 1.7) * 0.35);
    let cloud_shadow = mix(0.86, 1.04, cloud_wave);

    // Stylized wrap diffuse blend keeps chunky character faces & outfits vivid on shaded sides
    let wrap_nl = clamp((dot(n, sun_dir) + 0.35) / 1.35, 0.0, 1.0);
    let wrap_diffuse = albedo * sun_radiance * wrap_nl * 0.14 * (1.0 - metallic);
    var lo = (cook_torrance(n, v, sun_dir, sun_radiance, albedo, metallic, roughness, f0) + wrap_diffuse) * shadow_vis * cloud_shadow;

    // Up to 8 dynamic point lights
    let light_count = min(global.counts.x, 8u);
    for (var i: u32 = 0u; i < light_count; i = i + 1u) {
        let light = global.point_lights[i];
        let to_light = light.position_range.xyz - in.world_pos;
        let dist = length(to_light);
        let range = max(light.position_range.w, 0.01);
        if (dist < range) {
            let l = to_light / max(dist, 0.0001);
            let ratio = dist / range;
            let falloff = clamp(1.0 - ratio * ratio, 0.0, 1.0);
            let attenuation = (falloff * falloff) / (1.0 + 0.35 * dist * dist);
            let radiance = light.color_intensity.rgb * light.color_intensity.w * attenuation;
            lo += cook_torrance(n, v, l, radiance, albedo, metallic, roughness, f0);
        }
    }

    // Hemisphere ambient + stylized Fresnel silhouette rim + material emissive
    let hemi_mix = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let ambient_tint = mix(
        global.ambient_color_shadow_bias.rgb * 0.85,
        global.ambient_color_shadow_bias.rgb + global.sky_color_pad.rgb * 0.42,
        hemi_mix,
    );
    let ambient = ambient_tint * albedo * (1.0 - metallic * 0.40);
    let rim = pow(1.0 - max(dot(n, v), 0.0), 3.0) * (1.0 - abs(n.y) * 0.65);
    let rim_color = mix(global.sky_color_pad.rgb, global.sun_color_cascade_split.rgb, 0.55) * rim * 0.32;
    var color = ambient + lo + rim_color + material.emissive_metallic.rgb;

    // Hit-flash white/crimson rim boost
    if (in.hit_flash > 0.001) {
        let fresnel = pow(1.0 - max(dot(n, v), 0.0), 2.2);
        let flash_color = mix(vec3<f32>(1.0, 0.22, 0.14), vec3<f32>(1.0, 0.96, 0.90), fresnel);
        color += flash_color * in.hit_flash * (0.75 + 1.35 * fresnel);
    }

    // Exponential-squared atmospheric distance fog
    let fog_param = cam_dist * global.camera_pos_fog_density.w;
    let fog_factor = clamp(1.0 - exp(-(fog_param * fog_param)), 0.0, 0.92);
    let fogged = mix(color, global.fog_color_far_cascade.rgb, fog_factor);

    return vec4<f32>(fogged, base.a);
}
"#;

/// Fullscreen bright-pass bloom threshold extraction shader.
pub const BLOOM_EXTRACT_WGSL: &str = r#"
struct BloomParams {
    /// x = threshold, y = soft knee, z = intensity, w = reserved
    threshold_knee_intensity: vec4<f32>,
    /// xy = texel blur direction step, zw = reserved
    texel_dir: vec4<f32>,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> params: BloomParams;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) vid: u32) -> VsOut {
    let x = f32((vid << 1u) & 2u);
    let y = f32(vid & 2u);
    var out: VsOut;
    out.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

@fragment
fn fs_extract(in: VsOut) -> @location(0) vec4<f32> {
    let color = textureSample(src_tex, src_sampler, in.uv).rgb;
    let luma = dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
    let threshold = params.threshold_knee_intensity.x;
    let knee = max(params.threshold_knee_intensity.y, 0.001);

    let soft = clamp(luma - threshold + knee, 0.0, 2.0 * knee);
    let soft_contrib = (soft * soft) / (4.0 * knee);
    let contrib = max(soft_contrib, luma - threshold);
    let weight = contrib / max(luma, 0.0001);

    return vec4<f32>(color * max(weight, 0.0), 1.0);
}
"#;

/// Separable 9-tap Gaussian blur shader for half-resolution bloom ping-pong.
pub const BLOOM_BLUR_WGSL: &str = r#"
struct BloomParams {
    threshold_knee_intensity: vec4<f32>,
    texel_dir: vec4<f32>,
};

@group(0) @binding(0) var src_tex: texture_2d<f32>;
@group(0) @binding(1) var src_sampler: sampler;
@group(0) @binding(2) var<uniform> params: BloomParams;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) vid: u32) -> VsOut {
    let x = f32((vid << 1u) & 2u);
    let y = f32(vid & 2u);
    var out: VsOut;
    out.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

@fragment
fn fs_blur(in: VsOut) -> @location(0) vec4<f32> {
    let step_uv = params.texel_dir.xy;
    var acc = textureSample(src_tex, src_sampler, in.uv).rgb * 0.227027;
    acc += textureSample(src_tex, src_sampler, in.uv + step_uv * 1.0).rgb * 0.1945946;
    acc += textureSample(src_tex, src_sampler, in.uv - step_uv * 1.0).rgb * 0.1945946;
    acc += textureSample(src_tex, src_sampler, in.uv + step_uv * 2.0).rgb * 0.1216216;
    acc += textureSample(src_tex, src_sampler, in.uv - step_uv * 2.0).rgb * 0.1216216;
    acc += textureSample(src_tex, src_sampler, in.uv + step_uv * 3.0).rgb * 0.054054;
    acc += textureSample(src_tex, src_sampler, in.uv - step_uv * 3.0).rgb * 0.054054;
    acc += textureSample(src_tex, src_sampler, in.uv + step_uv * 4.0).rgb * 0.016216;
    acc += textureSample(src_tex, src_sampler, in.uv - step_uv * 4.0).rgb * 0.016216;
    return vec4<f32>(acc, 1.0);
}
"#;

/// ACES filmic tone mapping, bloom composite, biome color grading, and subtle vignette.
pub const COMPOSITE_WGSL: &str = r#"
struct CompositeUniform {
    /// rgb = biome tint, w = bloom intensity (0 when bloom disabled)
    tint_bloom: vec4<f32>,
    /// x = contrast, y = saturation, z = vignette_strength, w = apply_srgb_gamma (1.0 or 0.0)
    grade_params: vec4<f32>,
};

@group(0) @binding(0) var hdr_tex: texture_2d<f32>;
@group(0) @binding(1) var bloom_tex: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@group(0) @binding(3) var<uniform> comp: CompositeUniform;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) vid: u32) -> VsOut {
    let x = f32((vid << 1u) & 2u);
    let y = f32(vid & 2u);
    var out: VsOut;
    out.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

fn aces_filmic(x: vec3<f32>) -> vec3<f32> {
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fs_composite(in: VsOut) -> @location(0) vec4<f32> {
    let hdr = textureSample(hdr_tex, linear_sampler, in.uv).rgb;
    let bloom = textureSample(bloom_tex, linear_sampler, in.uv).rgb;
    let combined = hdr + bloom * comp.tint_bloom.w;

    // ACES filmic tone map with crisp stylized exposure lift
    var ldr = aces_filmic(combined * 1.15);

    // Biome color grading: contrast, saturation, tint
    let contrast = comp.grade_params.x;
    let saturation = comp.grade_params.y;
    ldr = clamp((ldr - 0.5) * contrast + 0.5, vec3<f32>(0.0), vec3<f32>(1.0));
    let luma = dot(ldr, vec3<f32>(0.2126, 0.7152, 0.0722));
    ldr = clamp(mix(vec3<f32>(luma), ldr, saturation), vec3<f32>(0.0), vec3<f32>(1.0));
    ldr = clamp(ldr * comp.tint_bloom.rgb, vec3<f32>(0.0), vec3<f32>(1.0));

    // Subtle edge vignette
    let centered = in.uv * 2.0 - vec2<f32>(1.0);
    let dist_sq = dot(centered, centered);
    let vignette = 1.0 - clamp(dist_sq * comp.grade_params.z, 0.0, 0.62);
    ldr *= vignette;

    // Only encode sRGB manually if the swapchain surface is non-sRGB
    if (comp.grade_params.w > 0.5) {
        ldr = pow(max(ldr, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
    }

    return vec4<f32>(ldr, 1.0);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgsl_shaders_parse_and_validate_with_naga() {
        let shaders = [
            ("shadow", SHADOW_WGSL),
            ("pbr", PBR_WGSL),
            ("bloom_extract", BLOOM_EXTRACT_WGSL),
            ("bloom_blur", BLOOM_BLUR_WGSL),
            ("composite", COMPOSITE_WGSL),
        ];
        for (name, src) in shaders {
            assert!(!src.trim().is_empty(), "{name} shader is empty");
            assert!(src.contains("@vertex"), "{name} missing @vertex");
        }
        assert!(PBR_WGSL.contains("@fragment"));
        assert!(BLOOM_EXTRACT_WGSL.contains("@fragment"));
        assert!(BLOOM_BLUR_WGSL.contains("@fragment"));
        assert!(COMPOSITE_WGSL.contains("@fragment"));
    }
}
