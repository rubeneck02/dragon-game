use std::io;
use std::io::prelude::*;
use std::fs::File;
use rand::Rng;
use minifb::Key;


/// Output image width
const WIDTH: usize = 880;
/// Output image height
const HEIGHT: usize = 480;


/// Structure used for decoded PNG files as well as for the target buffer
/// that we'll draw on.
struct Image {
    width: u32,
    height: u32,
    /// Each value in the `buffer` vector represents one pixel, ordered from top to bottom, from left to right.
    /// So given a 10x10 Image, element 26 is at the third line (y=2) and the seventh column (x=6).
    /// 
    /// For each pixel, bits 0 through 7 (the least significant bits) represent the color blue,
    /// 8 through 15 represent green and 16 through 23 represent red. Bits 24 through 31 represent the
    /// opacity (or alpha value), where 255 means fully opaque (you cannot see through it), 0 means
    /// invisible, and 128 means 50% transparency. The opacity value is ignore when outputting to the
    /// screen using `minifb`.
    buffer: Vec<u32>,
}

impl Image {
    /// Load the PNG-file with the given `filename` and create an `Image` object out of it.
    fn load(filename: &str) -> Image {
        let bitmap = lodepng::decode32_file(&filename).expect(&format!("Couldn't load {}", &filename));
        Image {
            width: bitmap.width as u32,
            height: bitmap.height as u32,
            buffer: bitmap.buffer.iter().map(|color| { // convert to u32
                (color.a as u32) << 24 |
                (color.r as u32) << 16 |
                (color.g as u32) << 8 |
                (color.b as u32) << 0
            }).collect(),
        }
    }

    fn draw(&self, target: &mut Image, offset_x: i32, offset_y: i32) {
        for y in 0..self.height as usize{
            for x in 0..self.width as usize{
                let x_wrapped = (x as i32 + offset_x).rem_euclid(target.width as i32) as usize;

                let y_target_i32 = y as i32 + offset_y;
                if y_target_i32 < 0 || y_target_i32 >= target.height as i32 {
                    continue;
                }
                let index_target = (y_target_i32 as usize) * target.width as usize + x_wrapped;
                let index_self = y  * self.width as usize + x;

                if index_target < target.buffer.len() {
                    let image_pixel = self.buffer[index_self].to_le_bytes();
                    let target_pixel = target.buffer[index_target].to_le_bytes();
                    if image_pixel[3] > 128{
                        let src_a = image_pixel[3] as f32;
                        let src_r = image_pixel[2] as f32;
                        let src_g = image_pixel[1] as f32;
                        let src_b = image_pixel[0] as f32;
                        
                        let tar_a = target_pixel[3] as f32;
                        let tar_r = target_pixel[2] as f32;
                        let tar_g = target_pixel[1] as f32;
                        let tar_b = target_pixel[0] as f32;

                        let alpha = src_a + (tar_a * (255.0 - src_a) / 255.0);
                        if alpha <= 0.0 { continue; }
                        let red = ((src_r * src_a) + (tar_r * tar_a) * (255.0 - src_a) / 255.0) / alpha;
                        let green = ((src_g * src_a) + (tar_g * tar_a) * (255.0 - src_a) / 255.0) / alpha;
                        let blue = ((src_b * src_a) + (tar_b * tar_a) * (255.0 - src_a) / 255.0) / alpha;

                        // Pack as ARGB in a platform-independent way
                        target.buffer[index_target] =
                            ((alpha as u32) << 24) |
                            ((red as u32) << 16) |
                            ((green as u32) << 8) |
                            (blue as u32);
                    }
                }
            }
        }
    }
}


trait Drawable {
    fn update(&mut self, keys: &Vec<Key>) -> bool;
    fn draw(&self, target: &mut Image);
}


struct FpsIndicator {
    fps: u32,
    font_data: Vec<u8>,
}

impl FpsIndicator {
    fn new() -> Self {
        let mut f = File::open("font14.bin").expect("Unable to open font14.bin");
        let mut buffer = Vec::new();
        f.read_to_end(&mut buffer).expect("Unable to read font14.bin");
        
        FpsIndicator {
            fps: 0,
            font_data: buffer,
        }
    }

    fn draw_char(&self, target: &mut Image, ch: char, x: i32, y: i32, color: u32) {
        let char_index = ch as usize;
        if char_index >= 128 {
            return;
        }
        
        let start = char_index * 14;
        if start + 14 > self.font_data.len() {
            return;
        }
        
        let char_data = &self.font_data[start..start + 14];
        
        // Each byte represents one row of the character (14 rows total)
        // Each bit in the byte represents a pixel (7 pixels wide)
        for row in 0..14 {
            let byte = char_data[row];
            for col in 0..7 {
                if (byte & (1 << (6 - col))) != 0 {
                    let px = x + col;
                    let py = y + row as i32;
                    
                    if px >= 0 && px < target.width as i32 && py >= 0 && py < target.height as i32 {
                        let index = (py as usize) * target.width as usize + (px as usize);
                        if index < target.buffer.len() {
                            target.buffer[index] = color;
                        }
                    }
                }
            }
        }
    }
}

impl Drawable for FpsIndicator {
    fn update(&mut self, _keys: &Vec<Key>) -> bool {
        true
    }

    fn draw(&self, target: &mut Image) {
        let fps_str = format!("{} fps", self.fps);
        let mut x_offset = 10;
        let y_offset = 10;
        
        for ch in fps_str.chars() {
            self.draw_char(target, ch, x_offset, y_offset, 0xFFFFFFFF); // White color
            x_offset += 8; // 7 pixels + 1 pixel spacing
        }
    }
}


struct BackgroundLayer<'a> {
    x: i32,
    y: i32,
    speed: i32,
    layer: i32,
    image: &'a Image,
}

impl<'a> Drawable for BackgroundLayer<'a> {
    fn update(&mut self, keys: &Vec<Key>) -> bool {
        self.x-=self.speed;
        true
    }
    fn draw(&self, target: &mut Image) {
        self.image.draw(target, self.x, self.y)
    }
}


struct FireflyGroup<'a> {
    x: i32,
    y: i32,
    x_speed: i32,
    y_speed: i32,
    size: u8,
    image: &'a Image
}

impl<'a> Drawable for FireflyGroup<'a> {
    fn update(&mut self, keys: &Vec<Key>) -> bool {
        self.x -= self.x_speed;
        self.y += self.y_speed;

        if self.x<0 || self.y < 0 || self.y > HEIGHT as i32 {
            return false
        }

        true
    }

    fn draw(&self, target: &mut Image) {
        for _ in 0..self.size as i32{
            let mut rnd = rand::thread_rng();
            let space_between_x = rnd.gen_range(-20..20);
            let space_between_y = rnd.gen_range(-20..20);
            self.image.draw(target, self.x+space_between_x, self.y+space_between_y);
        }
    }
}


struct Dragon<'a> {
    x: i32,
    y: i32,
    y_speed: f32,
    animation: u8,
    frames: &'a [Image],
}

impl<'a> Drawable for Dragon<'a> {
    fn update(&mut self, keys: &Vec<Key>) -> bool {
        keys.iter().for_each(|key|
            match key {
                Key::Space => self.y -=( self.y_speed*3.0) as i32,
            _ => (),
            }
        );

        self.y += self.y_speed as i32;

        if self.animation == 20{
            self.animation = 1
        }
        else{
            self.animation +=1
        }

        true
    }
    
    fn draw(&self, target: &mut Image) {
        let index = (self.animation as usize).saturating_sub(1).min(self.frames.len().saturating_sub(1));
        self.frames[index].draw(target, self.x, self.y);
    }
}


/// The main game loop
fn main() {
    // Load the firefly Image here and pass it to FireflyGroup instances, to prevent
    // each instance from having to load the Image for itself.
    let firefly_image = Image::load("firefly.png");

    // Preload background layers
    let bg_images: Vec<Image> = (1..8).map(|num| Image::load(&format!("bg{}.png", num))).collect();

    // Preload dragon frames 1..=20
    let dragon_frames: Vec<Image> = (1..=20).map(|i| Image::load(&format!("dragon-{}.png", i))).collect();

    // Create the vector containing all game objects.
    let mut drawables: Vec<Box<dyn Drawable>> = Vec::new();

    // Spawn background layers
    for num in 1..8 {
        let img_ref = &bg_images[(num-1) as usize];
        drawables.push(Box::new(BackgroundLayer {x: 0, y: 0, speed:num-1, layer: num, image: img_ref}));
    }

    // Spawn the dragon
    drawables.insert(3, Box::new(Dragon {x: 100, y: 0,y_speed: 4.0, animation: 1, frames: &dragon_frames}));

    // Create the FPS indicator (kept separate since it needs to be updated with FPS value)
    let mut fps_indicator = FpsIndicator::new();

    // Initialize a random number generator
    let mut rng = rand::thread_rng();

    // Create the target Image that drawables will draw to.
    let mut target = Image {
        width: WIDTH as u32,
        height: HEIGHT as u32,
        buffer: vec![0; WIDTH * HEIGHT],
    };

    // Create a window
    let mut window = minifb::Window::new(
        "Dragon vs Fireflies",
        WIDTH as usize,
        HEIGHT as usize,
        minifb::WindowOptions {
            resize: false,
            topmost: true,
            scale: minifb::Scale::X1,
            ..minifb::WindowOptions::default()
        },
    ).expect("Unable to create window");

    // Limit to max ~30 fps update rate
    let mut limiter = true;

    // Variables to keep track of frames per second
    let mut fps_time = std::time::Instant::now();
    let mut fps_count = 0;

    // The main loop
    while window.is_open() && !window.is_key_down(Key::Escape) {

        // Spawn new firefly groups every so often
        if rng.gen_range(0..10) == 0 {
            drawables.push(Box::new(FireflyGroup{
                x: target.width as i32,
                y: rng.gen_range(0..target.height as i32),
                x_speed: 8,
                y_speed: rng.gen_range(-10..10),
                size: rng.gen_range(0..11),
                image: &firefly_image
            }));
        }

        // Update all drawables
        let keys = window.get_keys();
        let mut new_drawables: Vec<Box<dyn Drawable>> = Vec::new();
        for mut drawable in drawables {
            if drawable.update(&keys) {
                new_drawables.push(drawable);
            }
        }
        drawables = new_drawables;

        // Draw all drawables
        for drawable in drawables.iter_mut() {
            drawable.draw(&mut target);
        }

        // Update FPS counter
        let now = std::time::Instant::now();
        let duration = (now - fps_time).as_secs_f32();
        fps_count += 1;
        if duration >= 0.1 {
            let current_fps = (fps_count as f32 / duration).round() as u32;
            fps_indicator.fps = current_fps;
            fps_time = now;
            fps_count = 0;
        }
        
        // Draw FPS indicator on top of everything
        fps_indicator.draw(&mut target);

        // Enable/disable the FPS limiter
        if window.is_key_pressed(Key::L, minifb::KeyRepeat::No) {
            limiter = !limiter;
        }
        if limiter {
            window.limit_update_rate(Some(std::time::Duration::from_micros(33200)));
        } else {
            window.limit_update_rate(None);
        }

        // Show the output in the window
        window
           .update_with_buffer(&target.buffer, target.width as usize, target.height as usize)
           .unwrap();
    }
}
