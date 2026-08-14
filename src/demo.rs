use bevy::asset::RenderAssetUsages;
use bevy::audio::AudioSink;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use image::RgbaImage;
use rand::Rng;
use tiny_skia::{Color, Pixmap, Transform};

use crate::audio::MusicChannel;

pub const WIDTH: u32 = 640;
pub const HEIGHT: u32 = 480;

const LOGO_BYTES: &[u8] = include_bytes!("../bb-firedemo.jpg");
const BT_LOGO_BYTES: &[u8] = include_bytes!("../binarytherapy.bmp");

const GRID: usize = 240;
const CELLS: usize = GRID * GRID;
const MAXI: usize = GRID - 1;
const PARTICLE_LIFE: i32 = 1000;

const PALETTE: [u32; 5] = [0x000000, 0x400040, 0x000080, 0xC00000, 0xFFFF00];

struct Particle {
    x: f32,
    y: f32,
    speed: f32,
    direction: f32,
    angle: f32,
    life: i32,
}

impl Particle {
    fn spawn(rng: &mut impl Rng) -> Self {
        let direction = rng.gen_range(0..360) as f32;
        Particle { x: 0.0, y: 0.0, speed: rng.gen_range(0.2..0.6), direction, angle: direction, life: PARTICLE_LIFE }
    }
}

#[derive(Component)]
pub struct DemoScreen;

#[derive(Resource)]
pub struct DemoState {
    cfb: Vec<u8>,
    cbb: Vec<u8>,
    particles: Vec<Particle>,
    gradient: Vec<[u8; 4]>,
    logo: RgbaImage,
    bt_logo: RgbaImage,
    quittime: f32,
    angl: f32,
    pixmap: Pixmap,
    image_handle: Handle<Image>,
}

fn build_gradient() -> Vec<[u8; 4]> {
    let mut gradient = vec![[0u8, 0, 0, 255]; 256];
    let mut ofs = 0usize;
    let mut grad = 0usize;
    while ofs < 255 {
        for i in 0..64usize {
            let perc = i as f32 / 63.0;
            let c1 = PALETTE[grad];
            let c2 = PALETTE[grad + 1];
            let r1 = ((c1 >> 16) & 0xFF) as f32;
            let g1 = ((c1 >> 8) & 0xFF) as f32;
            let b1 = (c1 & 0xFF) as f32;
            let r2 = ((c2 >> 16) & 0xFF) as f32;
            let g2 = ((c2 >> 8) & 0xFF) as f32;
            let b2 = (c2 & 0xFF) as f32;
            let idx = i + ofs;
            if idx < 256 {
                gradient[idx] = [(r1 * (1.0 - perc) + r2 * perc) as u8, (g1 * (1.0 - perc) + g2 * perc) as u8, (b1 * (1.0 - perc) + b2 * perc) as u8, 255];
            }
        }
        ofs += 64;
        grad += 1;
    }
    gradient
}

impl DemoState {
    pub fn new(image_handle: Handle<Image>) -> Self {
        let logo = image::load_from_memory(LOGO_BYTES).expect("bb-firedemo.jpg").to_rgba8();
        let bt_logo = image::load_from_memory(BT_LOGO_BYTES).expect("binarytherapy.bmp").to_rgba8();

        let mut rng = rand::thread_rng();
        let particles = (0..10).map(|_| Particle::spawn(&mut rng)).collect();

        DemoState {
            cfb: vec![0u8; CELLS],
            cbb: vec![0u8; CELLS],
            particles,
            gradient: build_gradient(),
            logo,
            bt_logo,
            quittime: 0.0,
            angl: 0.0,
            pixmap: Pixmap::new(WIDTH, HEIGHT).expect("demo pixmap"),
            image_handle,
        }
    }
}

pub struct DemoPlugin;

impl Plugin for DemoPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(30.0)).add_systems(Startup, setup).add_systems(FixedUpdate, tick);
    }
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let placeholder = Image::new_fill(
        Extent3d { width: WIDTH, height: HEIGHT, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    let handle = images.add(placeholder);

    commands.spawn((
        ImageNode::new(handle.clone()),
        Node { width: Val::Px(WIDTH as f32), height: Val::Px(HEIGHT as f32), ..default() },
        DemoScreen,
    ));

    commands.insert_resource(DemoState::new(handle));
}

fn tick(mut state: ResMut<DemoState>, mut images: ResMut<Assets<Image>>, mut sinks: Query<&mut AudioSink, With<MusicChannel>>) {
    let s = &mut *state;
    let mut rng = rand::thread_rng();
    fill(&mut s.pixmap, Color::BLACK);

    for p in &mut s.particles {
        p.x = p.x.clamp(-120.0, 119.0);
        p.y = p.y.clamp(-120.0, 119.0);

        let bofs = (p.x + 120.0) as usize + (p.y + 120.0) as usize * GRID;
        let mut valu = s.cfb[bofs] as i32 + 20;

        if valu < 80 {
            p.life -= 1;
        }

        if p.life <= 0 {
            *p = Particle::spawn(&mut rng);
        } else {
            valu = valu.min(255);
            s.cfb[bofs] = valu as u8;

            let surfangle = p.y.atan2(p.x).to_degrees();

            p.x += p.speed * p.direction.to_radians().cos();
            p.y += p.speed * p.direction.to_radians().sin();

            let dist = (p.x * p.x + p.y * p.y).sqrt();

            if dist > 100.0 {
                p.angle = surfangle - 180.0;
            } else if p.angle == p.direction {
                p.angle = rng.gen_range(0..361) as f32;
            }

            p.angle = p.angle.rem_euclid(360.0);
            p.direction = p.direction.rem_euclid(360.0);

            let angc = if p.angle < p.direction { 360.0 + p.angle - p.direction } else { p.angle - p.direction };

            if angc > 180.0 {
                p.direction -= 1.0;
            } else if angc > 0.0 {
                p.direction += 1.0;
            }
        }
    }

    for yco in 0..GRID {
        for xco in 0..GRID {
            let rb = s.cfb[xco + yco * GRID];
            if rb > 0 {
                let x1 = if xco == 0 { MAXI - 1 } else { xco - 1 };
                let x3 = if xco == MAXI { 1 } else { xco + 1 };
                let y1 = if yco == 0 { MAXI - 1 } else { yco - 1 };
                let y3 = if yco == MAXI { 1 } else { yco + 1 };

                let mut valu = rb as u32 * 4;
                valu += s.cfb[x1 + y1 * GRID] as u32;
                valu += s.cfb[xco + y1 * GRID] as u32 * 2;
                valu += s.cfb[x3 + y1 * GRID] as u32;
                valu += s.cfb[x1 + yco * GRID] as u32 * 2;
                valu += s.cfb[x3 + yco * GRID] as u32 * 2;
                valu += s.cfb[x1 + y3 * GRID] as u32;
                valu += s.cfb[xco + y3 * GRID] as u32 * 2;
                valu += s.cfb[x3 + y3 * GRID] as u32;
                valu >>= 4;

                s.cbb[xco + yco * GRID] = valu as u8;
            }
        }
    }

    std::mem::swap(&mut s.cfb, &mut s.cbb);

    for yco in 0..GRID {
        for xco in 0..GRID {
            let idx = xco + yco * GRID;
            let mut valu = s.cfb[idx];
            if valu > 0 {
                valu = if valu > 4 { valu - 4 } else { 0 };
                s.cfb[idx] = valu;

                let color = s.gradient[valu as usize];
                let sx = 160 + xco * 2;
                let sy = yco * 2;
                set_pixel(&mut s.pixmap, sx as i32, sy as i32, color);
                set_pixel(&mut s.pixmap, sx as i32 + 1, sy as i32, color);
                set_pixel(&mut s.pixmap, sx as i32, sy as i32 + 1, color);
                set_pixel(&mut s.pixmap, sx as i32 + 1, sy as i32 + 1, color);
            }
        }
    }

    blit_opaque(&mut s.pixmap, &s.logo, -160.0 + s.quittime * 2.5, 0.0);

    let bt_x = 640.0 - s.quittime;
    let bt_y = 466.0 - s.angl.to_radians().sin() * 16.0;
    blit_opaque(&mut s.pixmap, &s.bt_logo, bt_x, bt_y);

    s.angl += 12.5;
    if s.angl > 180.0 {
        s.angl -= 180.0;
    }

    if s.particles.len() < 20000 {
        for _ in 0..10 {
            s.particles.push(Particle::spawn(&mut rng));
        }
    }

    if s.quittime < 64.0 {
        s.quittime += 1.0;
        if let Ok(mut sink) = sinks.single_mut() {
            sink.set_volume(bevy::audio::Volume::Linear((s.quittime / 64.0).clamp(0.0, 1.0)));
        }
    }

    if let Some(image) = images.get_mut(&s.image_handle) {
        image.data = Some(s.pixmap.data().to_vec());
    }
}

fn fill(pixmap: &mut Pixmap, color: Color) {
    let mut paint = tiny_skia::Paint::default();
    paint.set_color(color);
    let rect = tiny_skia::Rect::from_ltrb(0.0, 0.0, pixmap.width() as f32, pixmap.height() as f32).expect("rect");
    pixmap.fill_rect(rect, &paint, Transform::identity(), None);
}

fn set_pixel(pixmap: &mut Pixmap, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= pixmap.width() as i32 || y >= pixmap.height() as i32 {
        return;
    }
    let w = pixmap.width() as usize;
    let idx = (y as usize * w + x as usize) * 4;
    pixmap.data_mut()[idx..idx + 4].copy_from_slice(&color);
}

fn blit_opaque(dst: &mut Pixmap, src: &RgbaImage, dst_x: f32, dst_y: f32) {
    for row in 0..src.height() {
        for col in 0..src.width() {
            let px = src.get_pixel(col, row);
            set_pixel(dst, dst_x as i32 + col as i32, dst_y as i32 + row as i32, [px.0[0], px.0[1], px.0[2], 255]);
        }
    }
}
