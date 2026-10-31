//! H1 dependency/scheduling gate, independent of the playable application.
use bevy_ecs::prelude::*;
use bevy_ecs::schedule::ExecutorKind;

#[derive(Resource, Default)]
struct Ticks(u64);

fn tick(mut ticks: ResMut<Ticks>) {
    ticks.0 += 1;
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut world = World::new();
    world.insert_resource(Ticks::default());
    let mut schedule = Schedule::default();
    schedule.set_executor_kind(ExecutorKind::SingleThreaded);
    schedule.add_systems(tick);
    for _ in 0..100 {
        schedule.run(&mut world);
    }
    assert_eq!(world.resource::<Ticks>().0, 100);
    pollster::block_on(gpu())?;
    println!("H1: 100 explicit ECS ticks; egui GPU texture readback at two sizes and DPI scales passed. Native input acceptance is separate.");
    Ok(())
}

async fn gpu() -> Result<(), Box<dyn std::error::Error>> {
    let instance = wgpu::Instance::default();
    let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions::default()).await.ok_or("no GPU")?;
    let (device, queue) = adapter.request_device(&wgpu::DeviceDescriptor { label: None, required_features: wgpu::Features::empty(), required_limits: wgpu::Limits::default() }, None).await?;
    println!("GPU: {:?}", adapter.get_info());
    let context = egui::Context::default();
    let mut renderer = egui_wgpu::Renderer::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb, None, 1);
    for (size, scale) in [([256, 128], 1.0), ([512, 256], 2.0)] {
        context.set_pixels_per_point(scale);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0] as f32 / scale, size[1] as f32 / scale))), ..Default::default() };
        let output = context.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("Rockport H1");
                ui.colored_label(egui::Color32::LIGHT_GREEN, "Shared wgpu renderer");
            });
        });
        for (id, delta) in &output.textures_delta.set { renderer.update_texture(&device, &queue, *id, delta); }
        let jobs = context.tessellate(output.shapes, output.pixels_per_point);
        let screen = egui_wgpu::ScreenDescriptor { size_in_pixels: size, pixels_per_point: output.pixels_per_point };
        let texture = device.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8UnormSrgb, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[] });
        let view = texture.create_view(&Default::default());
        let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (size[0]*size[1]*4) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut encoder = device.create_command_encoder(&Default::default());
        let commands = renderer.update_buffers(&device, &queue, &mut encoder, &jobs, &screen);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: None, color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })], depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None });
            renderer.render(&mut pass, &jobs, &screen);
        }
        encoder.copy_texture_to_buffer(texture.as_image_copy(), wgpu::ImageCopyBuffer { buffer: &buffer, layout: wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(size[0]*4), rows_per_image: Some(size[1]) } }, texture.size());
        queue.submit(commands.into_iter().chain(Some(encoder.finish())));
        let slice = buffer.slice(..); let (tx,rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| { let _ = tx.send(r); });
        device.poll(wgpu::Maintain::Wait); rx.recv()??;
        let bytes = slice.get_mapped_range();
        assert!(bytes.chunks_exact(4).any(|pixel| pixel[1] > 100), "egui never painted visible content");
        drop(bytes); buffer.unmap();
        for id in output.textures_delta.free { renderer.free_texture(&id); }
    }
    Ok(())
}
