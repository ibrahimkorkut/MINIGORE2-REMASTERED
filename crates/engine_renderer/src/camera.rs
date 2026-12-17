//! Top-down action camera with smooth follow, aim look-ahead, trauma screen shake, and ground raycast.

use engine_scene::FrustumPlanes;
use glam::{Mat4, Vec3, Vec4};

/// Smooth top-down / angled action camera tailored for Minigore-style twin-stick combat.
#[derive(Debug, Clone)]
pub struct TopDownCamera {
    pub target: Vec3,
    pub desired_target: Vec3,
    pub distance: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub pitch_deg: f32,
    pub yaw_deg: f32,
    pub fov_y_deg: f32,
    pub near: f32,
    pub far: f32,
    pub follow_speed: f32,
    pub look_ahead_distance: f32,
    pub trauma: f32,
    pub trauma_decay: f32,
    pub max_shake_offset: f32,
    pub shake_frequency: f32,
    shake_time: f32,
}

impl Default for TopDownCamera {
    fn default() -> Self {
        Self::new(Vec3::ZERO)
    }
}

impl TopDownCamera {
    /// Creates a new top-down camera centered on `target`.
    pub fn new(target: Vec3) -> Self {
        Self {
            target,
            desired_target: target,
            distance: 14.2,
            min_distance: 5.5,
            max_distance: 34.0,
            pitch_deg: 50.0,
            yaw_deg: 0.0,
            fov_y_deg: 42.0,
            near: 0.5,
            far: 220.0,
            follow_speed: 8.5,
            look_ahead_distance: 2.0,
            trauma: 0.0,
            trauma_decay: 2.4,
            max_shake_offset: 0.65,
            shake_frequency: 31.0,
            shake_time: 0.0,
        }
    }

    /// Updates `desired_target` with aim look-ahead on the XZ plane, smoothly interpolates `target`,
    /// and advances trauma screen-shake decay.
    pub fn follow(&mut self, focus_pos: Vec3, aim_dir: Vec3, dt: f32) {
        let dt = dt.max(0.0);
        let aim_xz = Vec3::new(aim_dir.x, 0.0, aim_dir.z);
        let look_offset = if aim_xz.length_squared() > 1e-6 {
            aim_xz.normalize() * self.look_ahead_distance
        } else {
            Vec3::ZERO
        };

        self.desired_target = focus_pos + look_offset;
        let alpha = 1.0 - (-self.follow_speed * dt).exp();
        self.target = self.target.lerp(self.desired_target, alpha);

        self.update_shake(dt);
    }

    /// Adds screen-shake trauma clamped to `[0.0, 1.0]`.
    pub fn add_trauma(&mut self, amount: f32) {
        if amount.is_finite() && amount > 0.0 {
            self.trauma = (self.trauma + amount).clamp(0.0, 1.0);
        }
    }

    /// Advances shake clock and decays trauma over time.
    pub fn update_shake(&mut self, dt: f32) {
        let dt = dt.max(0.0);
        if self.trauma > 0.0 {
            self.shake_time += dt;
            self.trauma = (self.trauma - self.trauma_decay * dt).max(0.0);
        }
    }

    /// Adjusts zoom `distance` by `delta`, clamped to `[min_distance, max_distance]`.
    pub fn zoom(&mut self, delta: f32) {
        self.distance = (self.distance + delta).clamp(self.min_distance, self.max_distance);
    }

    /// Sets zoom `distance`, clamped to `[min_distance, max_distance]`.
    pub fn set_distance(&mut self, distance: f32) {
        self.distance = distance.clamp(self.min_distance, self.max_distance);
    }

    /// Computes instantaneous world-space shake displacement from `trauma^2`.
    pub fn shake_offset(&self) -> Vec3 {
        if self.trauma <= 1e-5 {
            return Vec3::ZERO;
        }
        let mag = self.trauma * self.trauma * self.max_shake_offset;
        let t = self.shake_time * self.shake_frequency;
        let ox = (t * 1.13).sin() * 0.7 + (t * 2.37).cos() * 0.3;
        let oy = (t * 1.71 + 1.2).sin() * 0.5;
        let oz = (t * 1.49 + 2.4).cos() * 0.7 + (t * 2.11).sin() * 0.3;
        Vec3::new(ox, oy, oz) * mag
    }

    /// Returns the world-space camera eye position including pitch, yaw, distance, and shake.
    pub fn position(&self) -> Vec3 {
        let pitch = self.pitch_deg.clamp(15.0, 88.0).to_radians();
        let yaw = self.yaw_deg.to_radians();
        let horiz = self.distance * pitch.cos();
        let offset = Vec3::new(
            horiz * yaw.sin(),
            self.distance * pitch.sin(),
            horiz * yaw.cos(),
        );
        self.target + offset + self.shake_offset()
    }

    /// Alias for [`Self::position`].
    pub fn eye_position(&self) -> Vec3 {
        self.position()
    }

    /// Returns the right-handed view matrix looking from [`Self::position`] toward `target + shake`.
    pub fn view_matrix(&self) -> Mat4 {
        let shake = self.shake_offset();
        let look_at = self.target + shake * 0.65;
        let eye = self.position();
        Mat4::look_at_rh(eye, look_at, Vec3::Y)
    }

    /// Returns a right-handed perspective projection matrix using `wgpu` `[0, 1]` NDC depth.
    pub fn proj_matrix(&self, aspect: f32) -> Mat4 {
        let safe_aspect = aspect.max(0.01);
        Mat4::perspective_rh(
            self.fov_y_deg.clamp(20.0, 110.0).to_radians(),
            safe_aspect,
            self.near.max(0.05),
            self.far.max(self.near + 1.0),
        )
    }

    /// Returns the combined `proj * view` matrix.
    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        self.proj_matrix(aspect) * self.view_matrix()
    }

    /// Returns a mirrored `proj * view` matrix reflected across horizontal plane `y = plane_y`
    /// for real-time planar water/ice/puddle reflections.
    pub fn reflection_view_proj(&self, aspect: f32, plane_y: f32) -> Mat4 {
        let shake = self.shake_offset();
        let look_at = self.target + shake * 0.65;
        let eye = self.position();
        let mirrored_eye = Vec3::new(eye.x, 2.0 * plane_y - eye.y, eye.z);
        let mirrored_look = Vec3::new(look_at.x, 2.0 * plane_y - look_at.y, look_at.z);
        let refl_view = Mat4::look_at_rh(mirrored_eye, mirrored_look, Vec3::Y);
        self.proj_matrix(aspect) * refl_view
    }

    /// Extracts six normalized inward-pointing view-frustum planes for culling.
    pub fn frustum_planes(&self, aspect: f32) -> FrustumPlanes {
        FrustumPlanes::from_view_proj(self.view_proj(aspect))
    }

    /// Unprojects normalized device coordinates `(ndc_x, ndc_y)` in `[-1, 1]` onto the horizontal
    /// plane `y = plane_y`. Returns `None` if the ray is parallel to or points away from the plane.
    pub fn screen_to_ground_plane(
        &self,
        ndc_x: f32,
        ndc_y: f32,
        aspect: f32,
        plane_y: f32,
    ) -> Option<Vec3> {
        let vp = self.view_proj(aspect);
        if vp.determinant().abs() < 1e-8 {
            return None;
        }
        let inv_vp = vp.inverse();

        let near_clip = Vec4::new(ndc_x, ndc_y, 0.0, 1.0);
        let far_clip = Vec4::new(ndc_x, ndc_y, 1.0, 1.0);

        let near_world_h = inv_vp * near_clip;
        let far_world_h = inv_vp * far_clip;
        if near_world_h.w.abs() < 1e-6 || far_world_h.w.abs() < 1e-6 {
            return None;
        }

        let ray_origin = near_world_h.truncate() / near_world_h.w;
        let ray_end = far_world_h.truncate() / far_world_h.w;
        let ray_dir = (ray_end - ray_origin).normalize_or_zero();

        if ray_dir.y.abs() < 1e-6 {
            return None;
        }

        let t = (plane_y - ray_origin.y) / ray_dir.y;
        if t < 0.0 {
            return None;
        }

        Some(ray_origin + ray_dir * t)
    }

    /// Projects a 3D world point to 2D top-left screen coordinates `(x, y)` in pixels.
    /// Returns `Some(([x, y], in_front))`, where `in_front` is `true` when in front of the camera.
    pub fn world_to_screen(
        &self,
        world_pos: Vec3,
        viewport_size: [f32; 2],
    ) -> Option<([f32; 2], bool)> {
        let w = viewport_size[0].max(1.0);
        let h = viewport_size[1].max(1.0);
        let clip = self.view_proj(w / h) * Vec4::new(world_pos.x, world_pos.y, world_pos.z, 1.0);
        if clip.w.abs() < 1e-5 {
            return None;
        }
        let in_front = clip.w > 0.0;
        let inv_w = clip.w.abs().recip();
        let ndc_x = clip.x * inv_w;
        let ndc_y = clip.y * inv_w;
        let sx = (ndc_x * 0.5 + 0.5) * w;
        let sy = (0.5 - ndc_y * 0.5) * h;
        Some(([sx, sy], in_front))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_scene::is_sphere_visible;

    #[test]
    fn screen_to_ground_center_hits_target() {
        let cam = TopDownCamera::new(Vec3::new(4.0, 0.0, -7.0));
        let hit = cam
            .screen_to_ground_plane(0.0, 0.0, 16.0 / 9.0, 0.0)
            .expect("center ray hits ground");
        assert!((hit - cam.target).length() < 1e-3, "hit={hit:?}");
    }

    #[test]
    fn screen_to_ground_edges_follow_camera_axes() {
        let cam = TopDownCamera::new(Vec3::ZERO);
        let aspect = 16.0 / 9.0;
        let right_hit = cam
            .screen_to_ground_plane(0.5, 0.0, aspect, 0.0)
            .expect("right ray hits");
        let left_hit = cam
            .screen_to_ground_plane(-0.5, 0.0, aspect, 0.0)
            .expect("left ray hits");
        let up_hit = cam
            .screen_to_ground_plane(0.0, 0.5, aspect, 0.0)
            .expect("up ray hits");
        let down_hit = cam
            .screen_to_ground_plane(0.0, -0.5, aspect, 0.0)
            .expect("down ray hits");

        assert!(right_hit.x > 0.0);
        assert!(left_hit.x < 0.0);
        assert!((right_hit.x + left_hit.x).abs() < 1e-3);
        // Looking from +Z toward -Z, screen up maps to smaller Z (-Z forward).
        assert!(up_hit.z < down_hit.z);
    }

    #[test]
    fn frustum_planes_include_target_and_reject_behind_camera() {
        let cam = TopDownCamera::new(Vec3::ZERO);
        let frustum = cam.frustum_planes(16.0 / 9.0);
        assert!(is_sphere_visible(&frustum, Vec3::ZERO, 1.0));
        // Far behind the camera eye on +Z and above
        let behind = cam.position() + Vec3::new(0.0, 5.0, 20.0);
        assert!(!is_sphere_visible(&frustum, behind, 1.0));
    }

    #[test]
    fn follow_and_trauma_shake_behave_smoothly() {
        let mut cam = TopDownCamera::new(Vec3::ZERO);
        cam.add_trauma(0.8);
        assert!((cam.trauma - 0.8).abs() < 1e-6);

        cam.follow(Vec3::new(10.0, 0.0, 0.0), Vec3::X, 0.1);
        assert!(cam.target.x > 0.0 && cam.target.x < 12.5);
        assert!(cam.trauma < 0.8);
        assert!(cam.shake_offset().length() > 0.0);

        for _ in 0..30 {
            cam.update_shake(0.1);
        }
        assert_eq!(cam.trauma, 0.0);
        assert_eq!(cam.shake_offset(), Vec3::ZERO);
    }

    #[test]
    fn world_to_screen_projects_target_to_viewport_center() {
        let cam = TopDownCamera::new(Vec3::new(3.0, 0.0, -5.0));
        let ([sx, sy], in_front) = cam
            .world_to_screen(cam.target, [1280.0, 720.0])
            .expect("target should project");
        assert!(in_front);
        assert!((sx - 640.0).abs() < 1.0, "expected center x=640, got {sx}");
        assert!((sy - 360.0).abs() < 1.0, "expected center y=360, got {sy}");
    }
}
