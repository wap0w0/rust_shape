use std::f32::consts::PI;
use std::io::{Result, Write, stdout};
use std::thread::{sleep};
use std::time::Duration;

use terminal_size::{Height, Width, terminal_size};

const THETA_SPACING: f32 = 0.07;
const PHI_SPACING:   f32 = 0.02;

const ASCII:    &str = ".,-~:;=!*#$@";
const RADIUS:   f32  = 1.0;  // the radius of the circle.
const DISTANCE: f32  = 2.0;  // the object distance from the torus.
const POV:      f32  = 25.0; // the object distance from the viewer.

fn render_frame(
        rot_x:   f32, 
        rot_z:   f32,
        width:   usize,
        height:  usize,
        output:  &mut Vec<char>,
        zbuffer: &mut Vec<f32>
    ) -> Result<()> {  
    let scale: f32 = width as f32 * POV * 3.0 / (25.0 * (RADIUS + DISTANCE));
    
    let cos_x: f32 = rot_x.cos();
    let sin_x: f32 = rot_x.sin();

    let cos_z: f32 = rot_z.cos();
    let sin_z: f32 = rot_z.sin();
 
    output.fill(' ');
    zbuffer.fill(0.0);

    let mut theta: f32 = 0.0;

    while theta < 2.0 * PI {
        let cos_theta: f32 = theta.cos();
        let sin_theta: f32 = theta.sin();

        let mut phi: f32 = 0.0;

        while phi < 2.0 * PI {
            let cos_phi: f32 = phi.cos();
            let sin_phi: f32 = phi.sin();
        
            let circle_x: f32 = DISTANCE + RADIUS * cos_theta;
            let circle_y: f32 = RADIUS * sin_theta;

            let x: f32 = circle_x * (cos_z * cos_phi + sin_x * sin_z * sin_phi) - circle_y * cos_x * sin_z;
            let y: f32 = circle_x * (sin_z * cos_phi - sin_x * cos_z * sin_phi) + circle_y * cos_x * cos_z;
            let z: f32 = POV + cos_x * circle_x * sin_phi + circle_y * sin_x;

            let ooz: f32 = 1.0 / z;
    
            let xp: isize = ((width / 2) as f32 + scale * ooz * x) as isize;
            let yp: isize = ((height / 2) as f32 - scale * ooz * y) as isize;

            let lumen: f32 = cos_phi * cos_theta * sin_z - cos_x * cos_theta * sin_phi - 
                sin_x * sin_theta + cos_z * (cos_x * sin_theta - cos_theta * sin_x * sin_phi);

            if lumen > 0.0 
                && xp >= 0 && xp < width as isize 
                && yp >= 0 && yp < height as isize {
                
                let xp: usize = xp as usize;
                let yp: usize = yp as usize;
                
                let index: usize = yp * width + xp;
                
                if ooz > zbuffer[index] {
                    zbuffer[index] = ooz;

                    let lumen_index: usize = (lumen * 8.0) as usize;
                    let ascii_index: usize = lumen_index.min(ASCII.len() - 1);

                    output[index] = ASCII.as_bytes()[ascii_index] as char; 
                }
            }
            phi += PHI_SPACING;
        }
        theta += THETA_SPACING;
    }

    // move cursor to home pos 
    print!("\x1b[H");

    let mut stdout = stdout().lock();
    
    for y in 0..height {
        let start: usize = y * width;
        let end:   usize = start + width;

        // print the output into terminal
        for char in &output[start..end] {
            write!(stdout, "\x1b[48;2;0;0;0m\x1b[38;2;0;255;80m{char}")?;
        }
        writeln!(stdout)?;
    }

    stdout.flush()?;

    Ok(())
}

fn main() -> Result<()> {
    // clear the terminal and hide cursors
    print!("\x1b[2J\x1b[?25l");

    let mut x_val: f32 = 0.0_f32;
    let mut z_val: f32 = 0.0_f32;

    let mut output:  Vec<char> = Vec::new();
    let mut zbuffer: Vec<f32>  = Vec::new();

    loop {
        if let Some((Width(width), Height(height))) = terminal_size() {
            let width:  usize = width as usize;
            let height: usize = height as usize;

            let bsize: usize = width * height;
            
            output.resize(bsize, ' ');
            zbuffer.resize(bsize, 0.0);

            render_frame(
                x_val,
                z_val,
                width,
                height,
                &mut output,
                &mut zbuffer
            )?;
        }

        x_val += 0.04;
        z_val += 0.02;

        sleep(Duration::from_millis(30)); 
    }
}
