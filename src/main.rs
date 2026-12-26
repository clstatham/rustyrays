#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

pub mod aabb;
pub mod camera;
pub mod color;
pub mod common;
pub mod integrator;
pub mod interaction;
pub mod light;
pub mod material;
pub mod matrix;
// mod mesh;
pub mod distributions;
pub mod media;
pub mod onb;
pub mod primitive;
pub mod quaternion;
pub mod ray;
pub mod rng;
pub mod scene;
pub mod shape;
pub mod sphere;
pub mod texture;
pub mod transform;
pub mod vector;

use winit::{
    application::ApplicationHandler, dpi::LogicalSize, event::WindowEvent, event_loop::EventLoop,
    window::WindowAttributes,
};

use std::{sync::Arc, time::Instant};

use camera::SimpleCamera;
use integrator::{Integrator, PathIntegrator};
use light::ConstantInfiniteLight;
use material::Matte;
use media::MediumInterface;
use pixels::{Pixels, SurfaceTexture};
use primitive::Primitive;
use rayon::{
    iter::{IndexedParallelIterator, ParallelIterator},
    slice::ParallelSliceMut,
};
use rng::RngGen;
use scene::Scene;
use sphere::Sphere;
use texture::{ConstantValue, SolidColor};
use transform::Transform;

use color::*;
use common::*;
use vector::*;

const WIDTH: S = 640;
const HEIGHT: S = 400;
const ASPECT_RATIO: F = (WIDTH as F) / (HEIGHT as F);

struct World
where
    Self: Send + Sync,
{
    pub scene: Scene,
    pub cam: SimpleCamera,
    pub integrator: PathIntegrator,
    // max_depth: S,
    samples_per_pixel: S,
    rng: RngGen,
}

impl World {
    pub fn new(scene: Scene, cam: SimpleCamera, max_depth: S, samples_per_pixel: S) -> Self {
        Self {
            scene,
            cam,
            // max_depth,
            samples_per_pixel,
            rng: RngGen::new(),
            integrator: PathIntegrator::new(max_depth),
        }
    }

    pub fn preprocess(&mut self) {
        self.scene.preprocess();
        self.integrator.preprocess(&self.scene, &self.cam);
    }

    pub fn render_pixel(&self, x: S, y: S) -> Color3 {
        let mut out_col = black();
        for _ in 0..self.samples_per_pixel {
            let mut ray = self.cam.get_ray(point2(
                x as F + self.rng.sample_neg1_1(),
                y as F + self.rng.sample_neg1_1(),
            ));
            let col = self.integrator.li(&mut ray, &self.scene, 0, &self.rng);
            out_col += col / self.samples_per_pixel as F;
        }

        out_col
    }
}

struct App {
    pixels: Option<Pixels<'static>>,
    frame: Vec<u8>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let size = LogicalSize::new(WIDTH as f64, HEIGHT as f64);
        let window = event_loop
            .create_window(
                WindowAttributes::default()
                    .with_title("RustyRays")
                    .with_inner_size(size)
                    .with_min_inner_size(size)
                    .with_max_inner_size(size),
            )
            .unwrap();

        let mut pixels: Pixels<'static> = {
            let surface_texture = SurfaceTexture::new(WIDTH as u32, HEIGHT as u32, window);
            Pixels::new(WIDTH as u32, HEIGHT as u32, surface_texture).unwrap()
        };
        pixels.frame_mut().copy_from_slice(&self.frame);
        pixels.render().unwrap();
        self.pixels = Some(pixels);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        if let WindowEvent::CloseRequested = event {
            event_loop.exit();
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::init();

    let event_loop = EventLoop::new()?;

    let sky = color3(0.7, 0.8, 1.0);

    let objs: Scene = Scene {
        objs: vec![
            Primitive::new(
                Arc::new(Sphere::new(
                    false,
                    100.0,
                    Transform::new_translate(vec3(0.0, -100.01, 0.0)),
                    MediumInterface::new_empty(),
                )),
                Arc::new(Matte {
                    kd: Arc::new(SolidColor {
                        color: color3(0.1, 0.1, 1.0),
                    }),
                    bump_map: None,
                    sigma: Some(Arc::new(ConstantValue { val: 0.0 })),
                }),
                None,
            ),
            Primitive::new(
                Arc::new(Sphere::new(
                    false,
                    3.0,
                    Transform::new_translate(vec3(0.0, 3.0, 0.0)),
                    MediumInterface::new_empty(),
                )),
                Arc::new(Matte {
                    kd: Arc::new(SolidColor {
                        color: color3(1.0, 0.1, 0.1),
                    }),
                    bump_map: None,
                    sigma: Some(Arc::new(ConstantValue { val: 0.0 })),
                }),
                None,
            ),
        ],
        lights: vec![Box::new(ConstantInfiniteLight::new(
            Transform::new_identity(),
            sky,
            100000.0,
        ))],
    };
    let cam = SimpleCamera::new(point3(10.0, 10.0, 10.0), point3(0.0, 0.0, 0.0), 40.0);

    let mut world = World::new(objs, cam, 8, 100);

    world.preprocess();

    // Draw the current frame

    let chunk_size = HEIGHT / 5;
    assert_eq!(HEIGHT % chunk_size, 0);
    let start = Instant::now();
    println!("Rendering...");
    let mut frame = vec![0u8; WIDTH * HEIGHT * 4];
    {
        // let frame = pixels.frame_mut();
        frame.fill(0);
        frame
            .par_chunks_exact_mut(4 * chunk_size)
            .enumerate()
            .for_each(|(chunk_idx, chunk)| {
                let chunk_offset = chunk_size * chunk_idx;
                chunk
                    .par_chunks_exact_mut(4)
                    .enumerate()
                    .for_each(|(pixel_idx, pixel)| {
                        let i = chunk_offset + pixel_idx;
                        let x = i % WIDTH as S;
                        let y = i / WIDTH as S;
                        let rendered_pixel = world.render_pixel(x, y);
                        let rendered_pixel = color_to_pixel(rendered_pixel, 0.40);
                        pixel[0] = rendered_pixel[0];
                        pixel[1] = rendered_pixel[1];
                        pixel[2] = rendered_pixel[2];
                        pixel[3] = rendered_pixel[3];
                    });
            });
    }

    let end = Instant::now();
    println!("Done in {} seconds!", (end - start).as_secs_f32());

    event_loop.run_app(&mut App {
        frame,
        pixels: None,
    })?;

    Ok(())
}
