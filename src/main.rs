#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

pub mod aabb;
pub mod camera;
pub mod color;
pub mod common;
pub mod distributions;
pub mod integrator;
pub mod interaction;
pub mod light;
pub mod material;
pub mod matrix;
pub mod media;
pub mod primitive;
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
use vector::*;

const WIDTH: usize = 640;
const HEIGHT: usize = 400;
const ASPECT_RATIO: f64 = (WIDTH as f64) / (HEIGHT as f64);

struct World
where
    Self: Send + Sync,
{
    pub scene: Scene,
    pub cam: SimpleCamera,
    pub integrator: PathIntegrator,
    // max_depth: S,
    samples_per_pixel: usize,
    rng: RngGen,
}

impl World {
    pub fn new(
        scene: Scene,
        cam: SimpleCamera,
        max_depth: usize,
        samples_per_pixel: usize,
    ) -> Self {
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

    pub fn render_pixel(&self, x: usize, y: usize) -> Color3 {
        let mut out_col = Color3::BLACK;
        for _ in 0..self.samples_per_pixel {
            let mut ray = self.cam.get_ray({
                let x = x as f64 + self.rng.sample_neg1_1();
                let y = y as f64 + self.rng.sample_neg1_1();
                Point2::new(x, y)
            });
            let col = self.integrator.li(&mut ray, &self.scene, 0, &self.rng);
            out_col += col / self.samples_per_pixel as f64;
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

    let sky = Color3::new(0.7, 0.8, 1.0);

    let objs: Scene = Scene {
        objs: vec![
            Primitive::new(
                Arc::new(Sphere::new(
                    false,
                    100.0,
                    Transform::new_translate(Vec3::new(0.0, -100.01, 0.0)),
                    MediumInterface::new_empty(),
                )),
                Arc::new(Matte {
                    kd: Arc::new(SolidColor {
                        color: Color3::new(0.1, 0.1, 1.0),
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
                    Transform::new_translate(Vec3::new(0.0, 3.0, 0.0)),
                    MediumInterface::new_empty(),
                )),
                Arc::new(Matte {
                    kd: Arc::new(SolidColor {
                        color: Color3::new(1.0, 0.1, 0.1),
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
            1.0,
        ))],
    };
    let cam = SimpleCamera::new(
        Point3::new(10.0, 10.0, 10.0),
        Point3::new(0.0, 0.0, 0.0),
        40.0,
    );

    let mut world = World::new(objs, cam, 8, 100);

    world.preprocess();

    // Draw the current frame

    let chunk_size = HEIGHT / 5;
    assert_eq!(HEIGHT % chunk_size, 0);
    let start = Instant::now();
    println!("Rendering...");
    let mut frame = vec![0u8; WIDTH * HEIGHT * 4];
    {
        frame.fill(0);
        frame
            .par_chunks_exact_mut(4 * chunk_size)
            .enumerate()
            .for_each(|(chunk_idx, chunk)| {
                let chunk_offset = chunk_size * chunk_idx;
                chunk
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .enumerate()
                    .for_each(|(pixel_idx, pixel)| {
                        let i = chunk_offset + pixel_idx;
                        let x = i % WIDTH;
                        let y = i / WIDTH;
                        let rendered_pixel = world.render_pixel(x, y);
                        let rendered_pixel = rendered_pixel.to_pixel(0.40);
                        pixel[..4].copy_from_slice(&rendered_pixel[..4]);
                    });
            });
    }

    println!("Done in {} seconds!", start.elapsed().as_secs_f32());

    event_loop.run_app(&mut App {
        frame,
        pixels: None,
    })?;

    Ok(())
}
