//! Embedded WGSL shaders for shadow mapping, full PBR + planar reflection, hybrid RTX (SSAO/SSR/SSGI),
//! bloom, and ACES + Tilt-Shift diorama compositing.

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

/// Cook-Torrance GGX PBR shader with normal/ORM maps, play-doh clay shading, animated water/ice
/// planar reflections, 2-cascade Vogel-disk soft PCF shadows, and 16 dynamic point lights.
pub const PBR_WGSL: &str = r#"
const PI: f32 = 3.14159265359;

struct PointLight {
    position_range: vec4<f32>,
    color_intensity: vec4<f32>,
};

struct GlobalLighting {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    refl_view_proj: mat4x4<f32>,
    light_view_proj: array<mat4x4<f32>, 2>,
    camera_pos_fog_density: vec4<f32>,
    sun_dir_intensity: vec4<f32>,
    sun_color_cascade_split: vec4<f32>,
    ambient_color_shadow_bias: vec4<f32>,
    fog_color_far_cascade: vec4<f32>,
    sky_color_pad: vec4<f32>,
    counts: vec4<u32>,
    graphics_flags: vec4<u32>,
    fx_params: vec4<f32>,
    clip_plane: vec4<f32>,
    point_lights: array<PointLight, 16>,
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
    roughness_params: vec4<f32>,
    extra_flags: vec4<f32>,
};

@group(0) @binding(0) var<uniform> global: GlobalLighting;
@group(0) @binding(1) var shadow_map: texture_depth_2d_array;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;
@group(0) @binding(3) var planar_refl_tex: texture_2d<f32>;
@group(0) @binding(4) var planar_refl_sampler: sampler;

@group(1) @binding(0) var<uniform> skin: JointPalette;

@group(2) @binding(0) var<uniform> material: MaterialUniform;
@group(2) @binding(1) var albedo_tex: texture_2d<f32>;
@group(2) @binding(2) var normal_tex: texture_2d<f32>;
@group(2) @binding(3) var orm_tex: texture_2d<f32>;
@group(2) @binding(4) var material_sampler: sampler;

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
    @location(5) is_skinned: f32,
};

struct PbrOutput {
    @location(0) color: vec4<f32>,
    @location(1) normal_rough: vec4<f32>,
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
    out.is_skinned = select(0.0, 1.0, skin.is_skinned != 0u);
    return out;
}

@vertex
fn vs_planar_refl(input: VertexInput) -> VertexOutput {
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
    out.clip_pos = global.refl_view_proj * world_pos;
    out.world_pos = world_pos.xyz;
    out.world_normal = world_normal;
    out.uv = input.uv;
    out.tint = input.tint;
    out.hit_flash = input.hit_flash;
    out.is_skinned = select(0.0, 1.0, skin.is_skinned != 0u);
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

fn perturb_normal(
    n: vec3<f32>,
    dp1: vec3<f32>,
    dp2: vec3<f32>,
    duv1: vec2<f32>,
    duv2: vec2<f32>,
    map_sample: vec3<f32>,
    strength: f32,
) -> vec3<f32> {
    let dp2perp = cross(dp2, n);
    let dp1perp = cross(n, dp1);
    let t = dp2perp * duv1.x + dp1perp * duv2.x;
    let b = dp2perp * duv1.y + dp1perp * duv2.y;
    let invmax = inverseSqrt(max(dot(t, t), dot(b, b)) + 1e-8);
    let tbn = mat3x3<f32>(t * invmax, b * invmax, n);
    var map_n = map_sample * 2.0 - vec3<f32>(1.0);
    map_n.x *= strength;
    map_n.y *= strength;
    return normalize(tbn * normalize(map_n));
}

fn interleaved_gradient_noise(frag_xy: vec2<f32>) -> f32 {
    let magic = vec3<f32>(0.06711056, 0.00583715, 52.9829189);
    return fract(magic.z * fract(dot(frag_xy, magic.xy)));
}

fn sample_cascade_pcf(world_pos: vec3<f32>, n_dot_l: f32, cam_dist: f32, frag_xy: vec2<f32>) -> f32 {
    let shadow_q = global.fx_params.w;
    if (shadow_q < 0.5) {
        return 1.0;
    }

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

    if (shadow_q >= 2.5) {
        // 16-tap Vogel disk soft penumbra PCF
        let rot = interleaved_gradient_noise(frag_xy) * 6.2831853;
        let spread = texel_size * select(2.4, 3.0, inside_c0);
        for (var i: i32 = 0; i < 16; i = i + 1) {
            let fi = f32(i);
            let r = sqrt((fi + 0.5) / 16.0) * spread;
            let theta = fi * 2.3999632 + rot;
            let offset = vec2<f32>(cos(theta), sin(theta)) * r;
            shadow_sum += textureSampleCompareLevel(
                shadow_map,
                shadow_sampler,
                uv + offset,
                cascade_idx,
                depth_ref,
            );
        }
        shadow_sum /= 16.0;
    } else {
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
        shadow_sum /= 9.0;
    }

    let inside_any = uv.x >= 0.0 && uv.x <= 1.0 && uv.y >= 0.0 && uv.y <= 1.0 && ndc_z >= 0.0 && ndc_z <= 1.0;
    return select(1.0, shadow_sum, inside_any);
}

fn shade_surface(in: VertexOutput, allow_planar_refl: bool) -> PbrOutput {
    // Compute derivatives before any conditional discard/branch for strict SPIR-V uniformity
    let dp1 = dpdx(in.world_pos);
    let dp2 = dpdy(in.world_pos);
    let duv1 = dpdx(in.uv);
    let duv2 = dpdy(in.uv);

    let tex_sample = textureSample(albedo_tex, material_sampler, in.uv);
    let norm_sample = textureSample(normal_tex, material_sampler, in.uv).rgb;
    let orm_sample = textureSample(orm_tex, material_sampler, in.uv).rgb;

    let base = tex_sample * material.base_color * in.tint;
    let is_skinned = in.is_skinned > 0.5;
    let fade = clamp(in.tint.a, 0.0, 1.0);
    if (!is_skinned && base.a < 0.14) {
        discard;
    }
    if (is_skinned && fade < 0.35) {
        if (interleaved_gradient_noise(in.clip_pos.xy) * 0.35 > fade) {
            discard;
        }
    }
    if (is_skinned && fade >= 0.35 && base.a < 0.14) {
        discard;
    }

    let clay_enabled = global.graphics_flags.w == 1u;
    let surface_type = material.roughness_params.w; // 0 = std/clay, 1 = water/puddle, 2 = ice
    let time_s = global.sky_color_pad.w;

    // Combine ORM texture channels (R=AO, G=Roughness, B=Metallic) with scalar factors
    let ao_tex = mix(1.0, orm_sample.r, material.roughness_params.z);
    let metallic = clamp(material.emissive_metallic.w * orm_sample.b, 0.0, 1.0);
    var roughness = clamp(material.roughness_params.x * orm_sample.g, 0.04, 1.0);

    var n = normalize(in.world_normal);
    if (clay_enabled && material.roughness_params.y > 0.01) {
        n = perturb_normal(n, dp1, dp2, duv1, duv2, norm_sample, material.roughness_params.y);
    }

    // Animated wave ripples on water / puddles / ice
    if (surface_type >= 0.5 && global.fx_params.x >= 0.5) {
        let wave_uv1 = in.world_pos.xz * 0.24 + vec2<f32>(time_s * 0.18, -time_s * 0.12);
        let wave_uv2 = in.world_pos.xz * 0.42 + vec2<f32>(-time_s * 0.14, time_s * 0.22);
        let rip1 = textureSampleLevel(normal_tex, material_sampler, wave_uv1, 0.0).rgb * 2.0 - 1.0;
        let rip2 = textureSampleLevel(normal_tex, material_sampler, wave_uv2, 0.0).rgb * 2.0 - 1.0;
        let ripple = normalize(vec3<f32>((rip1.x + rip2.x) * 0.45, 2.2, (rip1.y + rip2.y) * 0.45));
        n = normalize(mix(n, ripple, select(0.32, 0.55, surface_type < 1.5)));
        roughness = select(0.06, 0.08, surface_type > 1.5);
    } else if (clay_enabled && material.extra_flags.x > 0.1) {
        // Subtle tactile sculpted play-doh micro-undulation
        let grain = sin(in.world_pos.x * 16.0 + in.world_pos.z * 9.0) * cos(in.world_pos.z * 15.0 - in.world_pos.y * 11.0);
        n = normalize(n + vec3<f32>(grain * 0.025, 0.0, -grain * 0.025));
    }

    let albedo = base.rgb;
    let f0 = mix(vec3<f32>(0.04), albedo, metallic);

    let to_cam = global.camera_pos_fog_density.xyz - in.world_pos;
    let cam_dist = length(to_cam);
    let v = to_cam / max(cam_dist, 0.0001);

    // Directional sun + 2-cascade shadow + subtle drifting cloud shadows
    let sun_dir = normalize(global.sun_dir_intensity.xyz);
    let sun_radiance = global.sun_color_cascade_split.rgb * global.sun_dir_intensity.w;
    let sun_n_dot_l = max(dot(n, sun_dir), 0.0);
    let shadow_vis = sample_cascade_pcf(in.world_pos, sun_n_dot_l, cam_dist, in.clip_pos.xy);

    let c_uv = in.world_pos.xz * 0.045 + vec2<f32>(time_s * 0.025, time_s * 0.014);
    let cloud_wave = 0.5 + 0.5 * (sin(c_uv.x) * cos(c_uv.y) * 0.65 + sin(c_uv.x * 2.3 + c_uv.y * 1.7) * 0.35);
    let cloud_shadow = mix(0.88, 1.04, cloud_wave);

    // Play-doh clay wrap diffuse + gentle translucent wrap keeps chunky silhouettes sculptural
    let wrap_bias = select(0.32, 0.48, clay_enabled && surface_type < 0.5);
    let wrap_nl = clamp((dot(n, sun_dir) + wrap_bias) / (1.0 + wrap_bias), 0.0, 1.0);
    let wrap_strength = select(0.14, 0.22, clay_enabled && surface_type < 0.5);
    let wrap_diffuse = albedo * sun_radiance * wrap_nl * wrap_strength * (1.0 - metallic);
    var lo = (cook_torrance(n, v, sun_dir, sun_radiance, albedo, metallic, roughness, f0) + wrap_diffuse) * shadow_vis * cloud_shadow;

    // Up to 16 dynamic point lights (muzzle flashes, pentagram, spores, explosions, lanterns)
    let light_count = min(global.counts.x, 16u);
    for (var i: u32 = 0u; i < light_count; i = i + 1u) {
        let light = global.point_lights[i];
        let to_light = light.position_range.xyz - in.world_pos;
        let dist = length(to_light);
        let range = max(light.position_range.w, 0.01);
        if (dist < range) {
            let l = to_light / max(dist, 0.0001);
            let ratio = dist / range;
            let falloff = clamp(1.0 - ratio * ratio, 0.0, 1.0);
            let attenuation = (falloff * falloff) / (1.0 + 0.28 * dist * dist);
            let radiance = light.color_intensity.rgb * light.color_intensity.w * attenuation;
            lo += cook_torrance(n, v, l, radiance, albedo, metallic, roughness, f0);
        }
    }

    // Hemisphere ambient with baked cavity AO + clay velvet silhouette rim
    let hemi_mix = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let ambient_tint = mix(
        global.ambient_color_shadow_bias.rgb * 0.80,
        global.ambient_color_shadow_bias.rgb + global.sky_color_pad.rgb * 0.45,
        hemi_mix,
    );
    let ambient = ambient_tint * albedo * ao_tex * (1.0 - metallic * 0.40);
    let rim = pow(1.0 - max(dot(n, v), 0.0), 2.8) * (1.0 - abs(n.y) * 0.62);
    let rim_color = mix(global.sky_color_pad.rgb, global.sun_color_cascade_split.rgb, 0.55) * rim * select(0.28, 0.38, clay_enabled);
    var color = ambient + lo + rim_color + material.emissive_metallic.rgb;

    // Real-time Planar Mirror Reflection + Sky Fresnel for Water, Puddles, and Ice
    if (allow_planar_refl && surface_type >= 0.5) {
        let fresnel_base = select(0.55, 0.45, surface_type > 1.5);
        let fresnel = mix(fresnel_base, 0.95, pow(1.0 - max(dot(n, v), 0.0), 2.4));
        let sky_env = mix(global.fog_color_far_cascade.rgb * 0.65, global.sky_color_pad.rgb * 0.95, clamp(n.y * 0.5 + 0.5, 0.0, 1.0));
        var refl_rgb = sky_env;

        if (global.graphics_flags.x >= 1u || global.fx_params.x >= 1.5) {
            let refl_clip = global.refl_view_proj * vec4<f32>(in.world_pos, 1.0);
            let refl_ndc = refl_clip.xyz / max(refl_clip.w, 0.0001);
            let dist_scale = select(0.026, 0.014, surface_type > 1.5);
            let raw_uv = vec2<f32>(refl_ndc.x * 0.5 + 0.5, 0.5 - refl_ndc.y * 0.5) + n.xz * dist_scale;
            let refl_uv = clamp(raw_uv, vec2<f32>(0.004), vec2<f32>(0.996));
            let planar_sample = textureSampleLevel(planar_refl_tex, planar_refl_sampler, refl_uv, 0.0).rgb * 1.18;
            let valid_uv = refl_ndc.x >= -1.05 && refl_ndc.x <= 1.05 && refl_ndc.y >= -1.05 && refl_ndc.y <= 1.05;
            refl_rgb = select(sky_env, mix(sky_env, planar_sample, 0.94), valid_uv);
        }

        // Blend crisp mirror reflection into dark water/puddle/ice absorption
        color = mix(color * 0.32, refl_rgb, fresnel);
    }

    // Hit-flash white/crimson rim boost
    if (in.hit_flash > 0.001) {
        let fresnel = pow(1.0 - max(dot(n, v), 0.0), 2.2);
        let flash_color = mix(vec3<f32>(1.0, 0.22, 0.14), vec3<f32>(1.0, 0.96, 0.90), fresnel);
        color += flash_color * in.hit_flash * (0.75 + 1.35 * fresnel);
    }

    // Exponential-squared atmospheric distance fog
    let fog_param = cam_dist * global.camera_pos_fog_density.w;
    let fog_factor = clamp(1.0 - exp(-(fog_param * fog_param)), 0.0, 0.92);
    var fogged = mix(color, global.fog_color_far_cascade.rgb, fog_factor);
    if (is_skinned && fade < 0.995) {
        let mist_fade = smoothstep(0.0, 1.0, fade);
        fogged = mix(global.fog_color_far_cascade.rgb, fogged, mist_fade);
    }

    var out: PbrOutput;
    out.color = vec4<f32>(fogged, select(base.a, 1.0, is_skinned && fade < 0.995));
    out.normal_rough = vec4<f32>(n * 0.5 + 0.5, roughness);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> PbrOutput {
    return shade_surface(in, true);
}

@fragment
fn fs_planar_refl(in: VertexOutput) -> @location(0) vec4<f32> {
    if (global.clip_plane.y > 0.5 && in.world_pos.y < global.clip_plane.w) {
        discard;
    }
    // Skip planar lookup inside the planar pass to guarantee zero texture feedback hazard
    let shaded = shade_surface(in, false);
    return shaded.color;
}
"#;

/// Fullscreen Hybrid RTX pass: SSAO contact shadows + Ray-Marched SSR + Ray-Marched SSGI bounce light.
pub const RTX_FX_WGSL: &str = r#"
struct RtxUniform {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    camera_pos_time: vec4<f32>,
    screen_size_inv: vec4<f32>,
    /// x = ssao (0/1), y = ssr (0/1), z = ssgi (0/1), w = ssr_strength
    flags: vec4<f32>,
    sky_color_pad: vec4<f32>,
};

@group(0) @binding(0) var hdr_tex: texture_2d<f32>;
@group(0) @binding(1) var gbuf_tex: texture_2d<f32>;
@group(0) @binding(2) var depth_tex: texture_depth_2d;
@group(0) @binding(3) var linear_sampler: sampler;
@group(0) @binding(4) var<uniform> rtx: RtxUniform;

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

fn load_depth_uv(uv: vec2<f32>) -> f32 {
    let max_px = vec2<i32>(i32(rtx.screen_size_inv.x) - 1, i32(rtx.screen_size_inv.y) - 1);
    let px = clamp(vec2<i32>(uv * rtx.screen_size_inv.xy), vec2<i32>(0), max_px);
    return textureLoad(depth_tex, px, 0);
}

fn world_pos_from_depth(uv: vec2<f32>, depth: f32) -> vec3<f32> {
    let ndc = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, depth, 1.0);
    let world_h = rtx.inv_view_proj * ndc;
    return world_h.xyz / max(world_h.w, 0.00001);
}

fn rtx_ign(frag_xy: vec2<f32>) -> f32 {
    let magic = vec3<f32>(0.06711056, 0.00583715, 52.9829189);
    return fract(magic.z * fract(dot(frag_xy, magic.xy)));
}

@fragment
fn fs_rtx_fx(in: VsOut) -> @location(0) vec4<f32> {
    let base_hdr = textureSampleLevel(hdr_tex, linear_sampler, in.uv, 0.0).rgb;
    let gbuf = textureSampleLevel(gbuf_tex, linear_sampler, in.uv, 0.0);
    let depth = load_depth_uv(in.uv);

    // Skip far sky pixels
    if (depth >= 0.9998) {
        return vec4<f32>(base_hdr, 1.0);
    }

    let world_pos = world_pos_from_depth(in.uv, depth);
    let normal = normalize(gbuf.xyz * 2.0 - 1.0);
    let roughness = clamp(gbuf.w, 0.04, 1.0);
    let v = normalize(rtx.camera_pos_time.xyz - world_pos);
    let rand_ang = rtx_ign(in.pos.xy) * 6.2831853;

    var color = base_hdr;

    // 1. Clay Crevice & Contact SSAO (10 golden-spiral hemisphere taps)
    if (rtx.flags.x > 0.5) {
        var occ = 0.0;
        let ssao_radius_px = 28.0;
        let texel = rtx.screen_size_inv.zw;
        for (var i: i32 = 0; i < 10; i = i + 1) {
            let fi = f32(i);
            let rad = ((fi + 0.5) / 10.0) * ssao_radius_px;
            let ang = fi * 2.3999632 + rand_ang;
            let s_uv = in.uv + vec2<f32>(cos(ang), sin(ang)) * rad * texel;
            if (s_uv.x > 0.002 && s_uv.x < 0.998 && s_uv.y > 0.002 && s_uv.y < 0.998) {
                let s_depth = load_depth_uv(s_uv);
                if (s_depth < 0.9998) {
                    let s_pos = world_pos_from_depth(s_uv, s_depth);
                    let diff = s_pos - world_pos;
                    let dist = length(diff);
                    if (dist > 0.04 && dist < 1.30) {
                        let nd = dot(normal, diff / dist);
                        let range_w = 1.0 - smoothstep(0.32, 1.30, dist);
                        occ += clamp(nd - 0.08, 0.0, 1.0) * range_w;
                    }
                }
            }
        }
        let ao_factor = clamp(1.0 - (occ / 10.0) * 0.95, 0.64, 1.0);
        color *= ao_factor;
    }

    // 2. Screen-Space Ray-Marched Reflections (SSR) on glossy puddles, wet clay pockets, ice & metal
    if (rtx.flags.y > 0.5 && roughness < 0.44) {
        let refl_dir = normalize(reflect(-v, normal));
        let fresnel = mix(0.12, 0.85, pow(1.0 - max(dot(normal, v), 0.0), 3.0)) * (1.0 - roughness * 2.0);
        var hit_uv = vec2<f32>(-1.0);
        var prev_pos = world_pos + normal * 0.04;
        var march_pos = prev_pos;
        var hit = false;

        for (var step_i: i32 = 1; step_i <= 20; step_i = step_i + 1) {
            let step_len = 0.22 + f32(step_i) * 0.045;
            prev_pos = march_pos;
            march_pos = march_pos + refl_dir * step_len;

            let clip = rtx.view_proj * vec4<f32>(march_pos, 1.0);
            if (clip.w <= 0.001) {
                break;
            }
            let ndc = clip.xyz / clip.w;
            let s_uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
            if (s_uv.x < 0.01 || s_uv.x > 0.99 || s_uv.y < 0.01 || s_uv.y > 0.99 || ndc.z < 0.0 || ndc.z > 1.0) {
                break;
            }
            let scene_d = load_depth_uv(s_uv);
            if (ndc.z > scene_d + 0.0002 && ndc.z < scene_d + 0.012) {
                var lo_p = prev_pos;
                var hi_p = march_pos;
                for (var b: i32 = 0; b < 3; b = b + 1) {
                    let mid = (lo_p + hi_p) * 0.5;
                    let m_clip = rtx.view_proj * vec4<f32>(mid, 1.0);
                    let m_ndc = m_clip.xyz / max(m_clip.w, 0.0001);
                    let m_uv = vec2<f32>(m_ndc.x * 0.5 + 0.5, 0.5 - m_ndc.y * 0.5);
                    let m_d = load_depth_uv(m_uv);
                    if (m_ndc.z > m_d) {
                        hi_p = mid;
                        hit_uv = m_uv;
                    } else {
                        lo_p = mid;
                    }
                }
                hit = hit_uv.x >= 0.0;
                break;
            }
        }

        if (hit) {
            let edge = min(min(hit_uv.x, 1.0 - hit_uv.x), min(hit_uv.y, 1.0 - hit_uv.y));
            let edge_fade = smoothstep(0.01, 0.14, edge);
            let ssr_sample = min(textureSampleLevel(hdr_tex, linear_sampler, hit_uv, 0.0).rgb, vec3<f32>(2.4));
            let weight = clamp(fresnel * edge_fade * rtx.flags.w, 0.0, 0.68);
            color = mix(color, max(color, ssr_sample * 1.12), weight);
        }
    }

    // 3. Screen-Space Ray-Marched Global Illumination (SSGI) clamped smooth indirect bounce
    if (rtx.flags.z > 0.5) {
        var gi_acc = vec3<f32>(0.0);
        let texel = rtx.screen_size_inv.zw;
        for (var i: i32 = 0; i < 12; i = i + 1) {
            let fi = f32(i);
            let rad = 18.0 + ((fi + 0.5) / 12.0) * 58.0;
            let ang = fi * 2.3999632 + rand_ang;
            let s_uv = in.uv + vec2<f32>(cos(ang), sin(ang)) * rad * texel;
            if (s_uv.x > 0.005 && s_uv.x < 0.995 && s_uv.y > 0.005 && s_uv.y < 0.995) {
                let s_depth = load_depth_uv(s_uv);
                if (s_depth < 0.9998) {
                    let s_pos = world_pos_from_depth(s_uv, s_depth);
                    let to_n = s_pos - world_pos;
                    let dist = length(to_n);
                    if (dist > 0.18 && dist < 6.5) {
                        let dir = to_n / dist;
                        let n_align = clamp(dot(normal, dir) * 0.65 + 0.35, 0.0, 1.0);
                        let s_col = min(textureSampleLevel(hdr_tex, linear_sampler, s_uv, 0.0).rgb, vec3<f32>(1.5));
                        let s_luma = dot(s_col, vec3<f32>(0.2126, 0.7152, 0.0722));
                        let emissive_boost = 1.0 + smoothstep(0.60, 1.50, s_luma) * 0.55;
                        let falloff = 1.0 / (1.0 + 0.25 * dist * dist);
                        gi_acc += s_col * n_align * falloff * emissive_boost;
                    }
                }
            }
        }
        color += (gi_acc / 12.0) * 0.26;
    }

    return vec4<f32>(color, 1.0);
}
"#;

/// Fullscreen bright-pass bloom threshold extraction shader.
pub const BLOOM_EXTRACT_WGSL: &str = r#"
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

/// ACES filmic tone mapping, bloom composite, Tilt-Shift diorama DoF, volumetric glow,
/// biome color grading, and subtle vignette.
pub const COMPOSITE_WGSL: &str = r#"
struct CompositeUniform {
    /// rgb = biome tint, w = bloom intensity (0 when bloom disabled)
    tint_bloom: vec4<f32>,
    /// x = contrast, y = saturation, z = vignette_strength, w = apply_srgb_gamma (1.0 or 0.0)
    grade_params: vec4<f32>,
    /// x = tilt_shift_dof (0/1), y = volumetric_atmosphere (0/1), z = inv_width, w = inv_height
    fx_params: vec4<f32>,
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
    var hdr = textureSample(hdr_tex, linear_sampler, in.uv).rgb;

    // Miniature Diorama Tilt-Shift Depth of Field (keeps playable center band razor sharp)
    if (comp.fx_params.x > 0.5) {
        let band = abs(in.uv.y - 0.52);
        let coc = smoothstep(0.25, 0.52, band);
        if (coc > 0.01) {
            let blur_px = coc * 3.8 * comp.fx_params.zw;
            var acc = hdr;
            acc += textureSampleLevel(hdr_tex, linear_sampler, clamp(in.uv + vec2<f32>(1.0, 0.0) * blur_px, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
            acc += textureSampleLevel(hdr_tex, linear_sampler, clamp(in.uv + vec2<f32>(-1.0, 0.0) * blur_px, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
            acc += textureSampleLevel(hdr_tex, linear_sampler, clamp(in.uv + vec2<f32>(0.0, 1.0) * blur_px, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
            acc += textureSampleLevel(hdr_tex, linear_sampler, clamp(in.uv + vec2<f32>(0.0, -1.0) * blur_px, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
            acc += textureSampleLevel(hdr_tex, linear_sampler, clamp(in.uv + vec2<f32>(0.7, 0.7) * blur_px, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
            acc += textureSampleLevel(hdr_tex, linear_sampler, clamp(in.uv + vec2<f32>(-0.7, 0.7) * blur_px, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
            acc += textureSampleLevel(hdr_tex, linear_sampler, clamp(in.uv + vec2<f32>(0.7, -0.7) * blur_px, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
            acc += textureSampleLevel(hdr_tex, linear_sampler, clamp(in.uv + vec2<f32>(-0.7, -0.7) * blur_px, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0).rgb;
            hdr = mix(hdr, acc / 9.0, coc * 0.85);
        }
    }

    let bloom = textureSample(bloom_tex, linear_sampler, in.uv).rgb;
    var combined = hdr + bloom * comp.tint_bloom.w;

    // Subtle volumetric atmospheric mist scatter near top horizon & edge highlights
    if (comp.fx_params.y > 0.5) {
        let horizon_haze = smoothstep(0.45, 0.0, in.uv.y) * 0.055;
        combined += bloom * 0.16 + comp.tint_bloom.rgb * horizon_haze;
    }

    // ACES filmic tone map with crisp stylized exposure lift
    var ldr = aces_filmic(combined * 1.14);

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
    let vignette = 1.0 - clamp(dist_sq * comp.grade_params.z, 0.0, 0.58);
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
            ("rtx_fx", RTX_FX_WGSL),
            ("bloom_extract", BLOOM_EXTRACT_WGSL),
            ("bloom_blur", BLOOM_BLUR_WGSL),
            ("composite", COMPOSITE_WGSL),
        ];
        for (name, src) in shaders {
            assert!(!src.trim().is_empty(), "{name} shader is empty");
            assert!(src.contains("@vertex"), "{name} missing @vertex");
            assert!(
                wgpu::naga::front::wgsl::parse_str(src).is_ok(),
                "{name} failed naga WGSL parse"
            );
        }
        assert!(PBR_WGSL.contains("@fragment"));
        assert!(RTX_FX_WGSL.contains("@fragment"));
        assert!(BLOOM_EXTRACT_WGSL.contains("@fragment"));
        assert!(BLOOM_BLUR_WGSL.contains("@fragment"));
        assert!(COMPOSITE_WGSL.contains("@fragment"));
    }
}
