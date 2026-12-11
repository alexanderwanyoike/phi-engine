use phi_core::Vec4;
use phi_scene::ImageFilter;
use phi_ui::UiImage;
use tiny_skia::{Pixmap, Point};

use phi_render::srgb_byte;

use crate::{linear_region::LinearRegion, ui_pixel};

pub(crate) fn draw_file(picture: &mut Pixmap, image: &UiImage, region: &LinearRegion) {
    let rect = image.rect;
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    let left = (rect.x - 0.5).ceil().max(0.0) as u32;
    let top = (rect.y - 0.5).ceil().max(0.0) as u32;
    let right = (rect.x + rect.width - 0.5)
        .ceil()
        .min(picture.width() as f32) as u32;
    let bottom = (rect.y + rect.height - 0.5)
        .ceil()
        .min(picture.height() as f32) as u32;
    let tint = Vec4::from_array(image.tint.to_linear());
    let width = region.alpha.width() as f32;
    let height = region.alpha.height() as f32;
    for y in top..bottom {
        for x in left..right {
            let point = Point::from_xy(
                (x as f32 + 0.5 - rect.x) / rect.width * width,
                (y as f32 + 0.5 - rect.y) / rect.height * height,
            );
            let color = region.rgba(point, ImageFilter::Smooth) * tint;
            ui_pixel::blend(
                picture,
                x as i32,
                y as i32,
                [srgb_byte(color.x), srgb_byte(color.y), srgb_byte(color.z)],
                color.w.clamp(0.0, 1.0),
            );
        }
    }
}
