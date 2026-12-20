use super::*;

impl Renderer {
    /// Diagnostic only. Use the very same reflection probe, wind, lens,
    /// shadow maps, HUD, weather and time of day for the entire sweep.
    pub(super) fn compare_grading(&mut self, dir: &std::path::Path, label: &str) -> Result<()> {
        let saved = self.graphics();
        self.world_mut().graphics.freeze_clock(true);
        let result = (|| {
            for (name, color_grading, grading_intensity) in [
                ("modern", ColorGrading::Modern, 1.),
                ("classic", ColorGrading::Classic2005, 1.),
                ("remastered", ColorGrading::Remastered2005, 1.),
                ("half", ColorGrading::Classic2005, 0.5),
                ("zero", ColorGrading::Classic2005, 0.),
            ] {
                self.set_graphics(graphics::GraphicsSettings {
                    color_grading,
                    grading_intensity,
                    ..saved
                });
                let frame = format!("{label}-{name}");
                self.capture(dir, &frame)?;
                if grading_intensity == 1. && std::env::var_os("ROCKPORT_GRAPHICS_BENCH").is_some() {
                    self.benchmark_view(dir, &frame)?;
                }
            }
            Ok(())
        })();
        self.set_graphics(saved);
        self.world_mut().graphics.freeze_clock(false);
        result
    }

    // Fixed input and camera cadence, with the normal per-frame upload budget.
    // Only the starting grid waits for residency. Exclude PNG readback from timing.
    pub(super) fn capture_approach(
        &mut self,
        dir: &std::path::Path,
        label: &str,
        driver: &mut impl Driver,
        frames: u32,
    ) -> Result<()> {
        let mut log = fs::File::create(dir.join(format!("{label}-approach.csv")))?;
        writeln!(log, "frame,kmh,eye_x,eye_y,eye_z,resident,uploads,frame_ms")?;
        for i in 1..=frames {
            let start = std::time::Instant::now();
            for _ in 0..2 {
                driver.step(
                    DrivingInput {
                        throttle: 1.,
                        ..Default::default()
                    },
                    1. / 120.,
                );
            }
            self.scene_updates(driver.take_scene_updates())?;
            let completed = self.pump_stream_uploads()?;
            if !completed.is_empty() {
                driver.sectors_ready(&completed);
                self.scene_updates(driver.residency_scene_updates())?;
            }
            driver.update_visuals(1. / 60.);
            let frame = driver.frame();
            self.driving_frame(&frame)?;
            self.hud_frame(driver.hud_frame());
            self.render()?;
            driver.rendered_props(&self.rendered_props());
            let ms = start.elapsed().as_secs_f64() * 1000.;
            let [x, y, z] = frame.camera_eye;
            writeln!(
                log,
                "{i},{:.3},{x},{y},{z},{},{},{ms:.3}",
                frame.speed_kmh,
                self.sectors.len(),
                completed.len()
            )?;
            if i % 30 == 0 || i == frames {
                self.capture(dir, &format!("{label}-{i:04}"))?;
                fs::write(
                    dir.join(format!("{label}-{i:04}-vehicle.txt")),
                    driver.telemetry(),
                )?;
            }
        }
        Ok(())
    }

    // Synchronous offscreen latency. Exclude streaming, presentation, PNG and readback.
    pub fn benchmark_view(&self, dir: &std::path::Path, label: &str) -> Result<()> {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("latency target"),
            size: wgpu::Extent3d {
                width: self.config.width,
                height: self.config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        // One aligned resolve per frame, one readback after the timed interval.
        let stride = wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT;
        let timer = self
            .device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
            .then(|| {
                let query = self.device.create_query_set(&wgpu::QuerySetDescriptor {
                    label: Some("frame duration"),
                    ty: wgpu::QueryType::Timestamp,
                    count: 2,
                });
                let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("frame timestamps"),
                    size: stride * 10000,
                    usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                });
                (query, buffer)
            });
        let mut samples = Vec::new();
        let mut encode = Vec::new();
        let mut start = std::time::Instant::now();
        for i in 0..10000 {
            if i == 40 {
                start = std::time::Instant::now();
                fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(dir.join("measuring"))?;
            }
            let t = std::time::Instant::now();
            let mut encoder = self.device.create_command_encoder(&Default::default());
            if let Some((q, _)) = &timer {
                encoder.write_timestamp(q, 0);
            }
            self.draw(&mut encoder, &view);
            if i >= 40 {
                encode.push(t.elapsed().as_secs_f64() * 1000.);
            }
            if let Some((q, buffer)) = &timer {
                encoder.write_timestamp(q, 1);
                encoder.resolve_query_set(q, 0..2, buffer, i * stride);
            }
            self.queue.submit(Some(encoder.finish()));
            self.device.poll(wgpu::Maintain::Wait);
            if i >= 40 {
                samples.push(t.elapsed().as_secs_f64() * 1000.);
                if start.elapsed().as_secs_f32() > 6. {
                    break;
                }
            }
        }
        fs::remove_file(dir.join("measuring"))?;
        samples.sort_by(f64::total_cmp);
        let n = samples.len();
        encode.sort_by(f64::total_cmp);
        fs::write(
            dir.join(format!("{label}-cpu.txt")),
            format!(
                "encode_ms={:.3} median_ms={:.3} p95_ms={:.3}\n",
                encode.iter().sum::<f64>() / n as f64,
                encode[n / 2],
                encode[n * 95 / 100]
            ),
        )?;
        if let Some((_, buffer)) = timer {
            let size = stride * n as u64;
            let read = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("timestamp readback"),
                size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut encoder = self.device.create_command_encoder(&Default::default());
            encoder.copy_buffer_to_buffer(&buffer, 40 * stride, &read, 0, size);
            self.queue.submit(Some(encoder.finish()));
            let (tx, rx) = std::sync::mpsc::channel();
            read.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
            self.device.poll(wgpu::Maintain::Wait);
            rx.recv()??;
            let period = f64::from(self.queue.get_timestamp_period()) / 1e6;
            let mut ms: Vec<_> = read
                .slice(..)
                .get_mapped_range()
                .chunks_exact(stride as usize)
                .map(|pair| {
                    let start = u64::from_ne_bytes(pair[..8].try_into().unwrap());
                    let end = u64::from_ne_bytes(pair[8..16].try_into().unwrap());
                    end.wrapping_sub(start) as f64 * period
                })
                .collect();
            ms.sort_by(f64::total_cmp);
            fs::write(
                dir.join(format!("{label}-gpu.txt")),
                format!(
                    "frames={n} mean_ms={:.3} median_ms={:.3} p95_ms={:.3}\n",
                    ms.iter().sum::<f64>() / n as f64,
                    ms[n / 2],
                    ms[n * 95 / 100]
                ),
            )?;
        }
        let mean = samples.iter().sum::<f64>() / n as f64;
        fs::write(
            dir.join(format!("{label}-latency.txt")),
            format!(
                "frames={n} mean_ms={mean:.3} median_ms={:.3} p95_ms={:.3} fps={:.2}\n",
                samples[n / 2],
                samples[n * 95 / 100],
                1000. / mean
            ),
        )?;
        Ok(())
    }
}

impl Renderer {
    pub(super) fn inspect_view(
        &mut self,
        dir: &std::path::Path,
        label: &str,
        frame: &DrivingFrame,
        inspect: bool,
    ) -> Result<()> {
        if std::env::var_os("ROCKPORT_INSPECT_GROUND").is_some() {
            for (name, eye, focus) in [
                ("field", [608., 167., -2665.], [595., 168., -2683.]),
                ("hedge", [641., 165.96, -2645.], [643., 165.46, -2648.]),
                ("hill", [604., 168., -2676.], [596., 168., -2683.]),
                ("slope", [507., 173., -2586.], [502., 170., -2577.]),
                ("verge", [420., 172.1, -2634.], [405., 171., -2634.]),
                ("litter", [353., 166.63, -2491.], [351., 165.9, -2494.]),
                ("grove", [322., 171., -2490.], [315., 174., -2511.]),
            ] {
                self.set_free_camera(eye, focus);
                self.capture(dir, name)?;
                if name == "hedge" {
                    self.benchmark_view(dir, name)?;
                }
            }
            return Ok(());
        }
        if std::env::var_os("ROCKPORT_INSPECT_ENVIRONMENT").is_some() {
            // Fixed world-space views at the street spawn, independent of the car.
            for (name, eye, focus) in [
                ("avenue", [354., 168.6, -2482.], [330., 171., -2507.]),
                ("canopy", [340., 172., -2506.], [327., 174., -2501.]),
                ("grove", [322., 171., -2490.], [315., 174., -2511.]),
                ("lane", [353., 167.6, -2491.], [351., 165.9, -2494.]),
                ("paving", [370., 167.9, -2473.], [367., 166., -2477.]),
                ("shops", [323., 173.7, -2555.1], [339., 174.2, -2556.]),
                ("display", [334., 171.5, -2550.], [339., 171.5, -2551.]),
                ("walk", [370., 167.55, -2473.], [373., 166.05, -2475.]),
            ] {
                self.set_free_camera(eye, focus);
                self.capture(dir, name)?;
            }
            return Ok(());
        }
        let camera = &self.camera;
        let offset = Mat4::from_rotation_y(camera.yaw) * Vec4::new(4.2, 1.45, -5.2, 0.);
        self.set_free_camera(
            (camera.target + offset.truncate()).into(),
            camera.target.into(),
        );
        self.capture(dir, &format!("{label}-detail"))?;
        if !inspect {
            return Ok(());
        }
        let transform = frame
            .mesh_transforms
            .first()
            .ok_or("car inspection requires body transforms")?;
        let pose = Mat4::from_cols_array_2d(&transform.matrix);
        for (angle, eye, focus) in [
            ("front", [2.75, 1.05, -3.8], [0., 0.62, -0.45]),
            ("rear", [-2.7, 1.1, 3.9], [0., 0.64, 0.5]),
            ("hood", [-0.3, 1.95, -2.85], [0., 0.74, -1.28]),
            ("wheel", [-2.64, 0.62, -2.03], [-0.86, 0.40, -1.36]),
        ] {
            let eye = pose.transform_point3(eye.into());
            let focus = pose.transform_point3(focus.into());
            self.set_free_camera(eye.into(), focus.into());
            self.capture(dir, &format!("{label}-{angle}"))?;
            if angle == "hood"
                && label == "street"
                && std::env::var_os("ROCKPORT_HOOD_SEQUENCE").is_some()
            {
                // A closed orbit over two full cubemap refreshes. Freeze the
                // vehicle, vary depth quantization and end at the initial eye.
                for i in 1..=12 {
                    let phase = std::f32::consts::TAU * i as f32 / 12.;
                    let delta = Vec3::new(phase.sin() * 0.035, (phase.cos() - 1.) * 0.012, 0.);
                    self.set_free_camera((eye + delta).into(), focus.into());
                    self.capture(dir, &format!("hood-check-{i:02}"))?;
                }
            }
        }
        Ok(())
    }
}
