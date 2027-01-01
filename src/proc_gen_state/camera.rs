use cgmath::{InnerSpace, Point3, SquareMatrix, Vector3, Vector4};
use winit::{event::DeviceEvent::Key, keyboard::KeyCode};

use crate::proc_gen_state::camera;

#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::from_cols(
    Vector4::new(1.0, 0.0, 0.0, 0.0),
    Vector4::new(0.0, 1.0, 0.0, 0.0),
    Vector4::new(0.0, 0.0, 0.5, 0.0),
    Vector4::new(0.0, 0.0, 0.5, 1.0),
);

pub struct Camera {
    eye: Point3<f32>,
    target: Point3<f32>,
    up: Vector3<f32>,
    aspect: f32,
    fovy: f32,
    znear: f32,
    zfar: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    view_proj: [[f32; 4]; 4],
}

pub struct CameraController {
    speed: f32,
    is_forward_pressed: bool,
    is_backward_pressed: bool,
    is_left_pressed: bool,
    is_right_pressed: bool,
    is_up_pressed: bool,
    is_down_pressed: bool,
    is_right_rot_pressed: bool,
    is_left_rot_pressed: bool,
    is_up_rot_pressed: bool,
    is_down_rot_pressed: bool,
}

impl Camera {
    pub fn new(
        eye: Point3<f32>,
        target: Point3<f32>,
        up: Vector3<f32>,
        aspect: f32,
        fovy: f32,
        znear: f32,
        zfar: f32,
    ) -> Self {
        Self {
            eye,
            target,
            up,
            aspect,
            fovy,
            znear,
            zfar,
        }
    }
    fn build_view_projection_matrix(&self) -> cgmath::Matrix4<f32> {
        let view = cgmath::Matrix4::look_at_rh(self.eye, self.target, self.up);
        let proj = cgmath::perspective(cgmath::Deg(self.fovy), self.aspect, self.znear, self.zfar);

        return OPENGL_TO_WGPU_MATRIX * proj * view;
    }
}

impl CameraUniform {
    pub fn new() -> Self {
        Self {
            view_proj: cgmath::Matrix4::identity().into(),
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera) {
        self.view_proj = camera.build_view_projection_matrix().into();
    }
}

impl CameraController {
    pub fn new(speed: f32) -> Self {
        Self {
            speed,
            is_forward_pressed: false,
            is_backward_pressed: false,
            is_left_pressed: false,
            is_right_pressed: false,
            is_up_pressed: false,
            is_down_pressed: false,
            is_up_rot_pressed: false,
            is_down_rot_pressed: false,
            is_right_rot_pressed: false,
            is_left_rot_pressed: false,
        }
    }

    pub fn handle_key(&mut self, code: KeyCode, is_pressed: bool) -> bool {
        match code {
            KeyCode::KeyW => {
                self.is_forward_pressed = is_pressed;
                true
            }
            KeyCode::KeyS => {
                self.is_backward_pressed = is_pressed;
                true
            }
            KeyCode::KeyA => {
                self.is_left_pressed = is_pressed;
                true
            }
            KeyCode::KeyD => {
                self.is_right_pressed = is_pressed;
                true
            }
            KeyCode::KeyQ => {
                self.is_up_pressed = is_pressed;
                true
            }
            KeyCode::KeyE => {
                self.is_down_pressed = is_pressed;
                true
            }
            KeyCode::ArrowUp => {
                self.is_up_rot_pressed = is_pressed;
                true
            }
            KeyCode::ArrowDown => {
                self.is_down_rot_pressed = is_pressed;
                true
            }
            KeyCode::ArrowLeft => {
                self.is_left_rot_pressed = is_pressed;
                true
            }
            KeyCode::ArrowRight => {
                self.is_right_rot_pressed = is_pressed;
                true
            }
            _ => false,
        }
    }

    pub fn update_camera(&self, camera: &mut Camera) {
        let forward = camera.target - camera.eye;
        let forward_norm = forward.normalize();
        let forward_mag = forward.magnitude();

        if self.is_forward_pressed && forward_mag > self.speed {
            camera.eye += forward_norm * self.speed;
        }
        if self.is_backward_pressed {
            camera.eye -= forward_norm * self.speed;
        }

        let right = forward_norm.cross(camera.up);

        let forward = camera.target - camera.eye;
        let forward_mag = forward.magnitude();
        let cur_pos = camera.target;

        if self.is_right_rot_pressed {
            camera.eye = cur_pos - (forward + right * self.speed).normalize() * forward_mag;
        }
        if self.is_left_rot_pressed {
            camera.eye = cur_pos - (forward - right * self.speed).normalize() * forward_mag;
        }
        if self.is_up_rot_pressed {
            camera.eye = cur_pos - (forward - camera.up * self.speed).normalize() * forward_mag;
        }
        if self.is_down_rot_pressed {
            camera.eye = cur_pos - (forward + camera.up * self.speed).normalize() * forward_mag;
        }

        let forward = camera.target - camera.eye;
        let forward_norm = forward.normalize();
        let forward_mag = forward.magnitude();
        let right = forward_norm.cross(camera.up);
        let translate_mag = forward_mag * 0.001;

        if self.is_right_pressed {
            camera.eye += (right * self.speed).normalize() * translate_mag;
            camera.target += (right * self.speed).normalize() * translate_mag;
        }
        if self.is_left_pressed {
            camera.eye -= (right * self.speed).normalize() * translate_mag;
            camera.target -= (right * self.speed).normalize() * translate_mag;
        }
        if self.is_up_pressed {
            camera.eye += (camera.up * self.speed).normalize() * translate_mag;
            camera.target += (camera.up * self.speed).normalize() * translate_mag;
        }
        if self.is_down_pressed {
            camera.eye -= (camera.up * self.speed).normalize() * translate_mag;
            camera.target -= (camera.up * self.speed).normalize() * translate_mag;
        }
    }
}
