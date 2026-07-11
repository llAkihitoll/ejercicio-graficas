use raylib::prelude::*;

fn main() {
    let image_width = 500;
    let image_height = 500;

    let mut new_image = Image::gen_image_color(
        image_width,
        image_height,
        Color::BLACK
    );

    dibujar_plasma(&mut new_image, image_width, image_height);

    new_image.draw_circle_lines(
        image_width / 2,
        image_height / 2,
        180,
        Color::WHITE
    );

    let output_file_name = "Mi_primera_imagen.png";

    new_image.export_image(output_file_name);

    println!("Imagen generada y guardada como: {}", output_file_name);
}

fn dibujar_plasma(image: &mut Image, width: i32, height: i32) {
    for y in 0..height {
        for x in 0..width {
            let fx = x as f32;
            let fy = y as f32;

            let onda = (fx * 0.04).sin()
                + (fy * 0.04).sin()
                + ((fx + fy) * 0.02).sin()
                + ((fx * fx + fy * fy).sqrt() * 0.04).sin();

            // onda queda entre -4.0 y 4.0; lo normalizamos a un tono de 0 a 360 grados
            let tono = ((onda + 4.0) / 8.0) * 360.0;

            let color = Color::color_from_hsv(tono, 0.85, 0.95);

            image.draw_pixel(x, y, color);
        }
    }
}