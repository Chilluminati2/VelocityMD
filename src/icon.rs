// Icon loading module
use image;
use std::path::Path;

pub fn load_app_icon() -> egui::IconData {
    // Try multiple possible locations for the icon
    let possible_paths = vec![
        "icon.png",
        "./icon.png",
        "../icon.png",
        "../../icon.png",
    ];
    
    for path in possible_paths {
        if Path::new(path).exists() {
            if let Ok(img) = image::open(path) {
                let rgba_image = img.to_rgba8();
                let (width, height) = rgba_image.dimensions();
                
                println!("✓ Successfully loaded icon from: {}", path);
                
                return egui::IconData {
                    rgba: rgba_image.into_raw(),
                    width,
                    height,
                };
            }
        }
    }
    
    println!("⚠ icon.png not found, using generated icon");
    
    // Fallback: Generate a gradient icon if file not found
    generate_default_icon()
}

fn generate_default_icon() -> egui::IconData {
    let icon_size = 64;
    let mut rgba = Vec::with_capacity(icon_size * icon_size * 4);
    
    for y in 0..icon_size {
        for x in 0..icon_size {
            let center_x = icon_size as f32 / 2.0;
            let center_y = icon_size as f32 / 2.0;
            let dx = x as f32 - center_x;
            let dy = y as f32 - center_y;
            let distance = ((dx * dx + dy * dy).sqrt() / center_x).min(1.0);
            
            // Purple to blue gradient with circular falloff
            let r = ((0.6 - distance * 0.4) * 160.0) as u8;
            let g = ((0.4 + distance * 0.4) * 120.0) as u8;
            let b = (200.0 + distance * 55.0).min(255.0) as u8;
            let a = 255;
            
            rgba.push(r);
            rgba.push(g);
            rgba.push(b);
            rgba.push(a);
        }
    }
    
    egui::IconData {
        rgba,
        width: icon_size as u32,
        height: icon_size as u32,
    }
}
