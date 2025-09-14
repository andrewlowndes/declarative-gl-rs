use cpal::{
    SampleFormat, SampleRate, StreamConfig, SupportedBufferSize,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use declarative_gl::*;
use std::{collections::HashMap, thread};
use std::{
    sync::{Arc, RwLock, mpsc},
    time::Duration,
};

fn main() -> Result<(), BoxedError> {
    const SAMPLE_RATE: SampleRate = SampleRate(44100);
    const NUM_CHANNELS: u32 = 2;
    const BUFFER_SIZE: u32 = 4096; //32x32=1024=0.02seconds = 50fps needed, 64x64=4096=0.09seconds = 11fps needed
    const SAMPLE_FORMAT: SampleFormat = SampleFormat::F32;

    const NUM_ITEMS: usize = BUFFER_SIZE as usize; // number of samples
    const RESULT_ITEMS: usize = NUM_ITEMS * NUM_CHANNELS as usize;
    const RESULT_BUFFER_SIZE: usize = RESULT_ITEMS * size_of::<f32>();

    // create an app just to get access to the gl context
    example(
        |ctx| {
            let gl = ctx.gl;

            let shader = Shader::new(
                Arc::clone(&gl),
                CreateShader {
                    vertex_shader: ShaderStage {
                        source: r#"#version 410 core
                    uniform int frame_start;

                    out vec2 samples;

                    void main() {
                        float time = float(frame_start + gl_VertexID) / 44100.0;
                        float value = sin(6.2831 * 440.0 * time) * exp(-3.0 * time);

                        // use the same value for both channels for now
                        samples = vec2(value);
                    }
                    "#
                        .to_string(),
                    },
                    fragment_shader: ShaderStage {
                        source: r#"#version 410 core
                    precision highp float;

                    void main() {
                        discard;
                    }
                    "#
                        .to_string(),
                    },
                    transform_feedback: Some(TransformFeedback {
                        buffer_mode: TransformFeedbackBufferMode::SeparateAttribs,
                        varyings: vec!["samples".to_string()],
                    }),
                    ..Default::default()
                },
            )?;

            let frame_start_uniform = Arc::new(RwLock::new(LocalArray::Int32(vec![0])));

            let samples_data = Arc::new(RwLock::new(LocalArray::Float32(zeros::<f32>(
                RESULT_ITEMS as u32,
            ))));

            let samples_buffer = Arc::new(Buffer::new(
                Arc::clone(&gl),
                CreateBuffer {
                    usage: BufferUsage::StreamRead,
                    size: Some(RESULT_BUFFER_SIZE as i32),
                    ..Default::default()
                },
            )?);

            let mut rendering_loop = RenderingLoop::new(
                Arc::clone(&gl),
                vec![
                    Command::Draw(Box::new(Draw::new(
                        Arc::clone(&gl),
                        CreateDraw {
                            mode: DrawMode::Points,
                            count: NUM_ITEMS as u32,
                            program: Some(Box::new(shader)),
                            uniforms: HashMap::from([(
                                "frame_start".to_string(),
                                UniformBinding::LocalArray(UniformLocalArray {
                                    value: Some(Box::new(frame_start_uniform.clone())),
                                }),
                            )]),
                            transform_feedback: Some(DrawTransformFeedback {
                                mode: DrawTransformFeedbackMode::Points,
                                varyings: DrawTransformFeedbackVaryings::Separate(HashMap::from([
                                    (
                                        "samples".to_string(),
                                        TransformFeedbackVaryingsBinding {
                                            buffer: Some(Box::new(samples_buffer.clone())),
                                            size: RESULT_BUFFER_SIZE as isize,
                                            ..Default::default()
                                        },
                                    ),
                                ])),
                            }),
                            ..Default::default()
                        },
                    )?)),
                    Command::Copy(Copy::GetBufferSubData(GetBufferSubData::new(
                        Arc::clone(&gl),
                        CreateGetBufferSubData {
                            buffer: Some(Box::new(samples_buffer)),
                            dst_data: Some(Box::new(samples_data.clone())),
                            ..Default::default()
                        },
                    ))),
                ],
            );

            // we can control rendering of the rendering loop by manually running inside of another thread
            let render_samples = Arc::new(RwLock::new([0.0f32; RESULT_ITEMS]));

            let (render_sender, render_receiver) = mpsc::channel::<i32>();

            // create our opengl in a separate thread
            let render_samples_copy = Arc::clone(&render_samples);

            thread::spawn(move || {
                // we are now ready to process so setup the audio device
                let host = cpal::default_host();
                let output_devices = host
                    .output_devices()
                    .expect("Could not find audio output devices");

                let device_list = output_devices.collect::<Vec<_>>();

                // find a compatible device
                // we will hard-code a sample-rate, format and buffer size at this time
                let device = device_list
                    .iter()
                    .find(|device| {
                        if !device.supports_output() {
                            return false;
                        }

                        let Ok(mut output_configs) = device.supported_output_configs() else {
                            return false;
                        };

                        output_configs.any(|config| {
                            let SupportedBufferSize::Range {
                                min: min_range,
                                max: max_range,
                            } = config.buffer_size()
                            else {
                                return false;
                            };

                            config.channels() == (NUM_CHANNELS as u16)
                                && config.sample_format() == SAMPLE_FORMAT
                                && config.min_sample_rate() <= SAMPLE_RATE
                                && config.max_sample_rate() >= SAMPLE_RATE
                                && min_range <= &BUFFER_SIZE
                                && max_range >= &BUFFER_SIZE
                        })
                    })
                    .expect("No suitable audio device found");

                let mut frame_start = 0;

                render_sender.send(0).expect("Could not start renderer");

                let render_samples_copy = Arc::clone(&render_samples);
                let output_stream = device
                    .build_output_stream(
                        &StreamConfig {
                            channels: NUM_CHANNELS as u16,
                            sample_rate: SAMPLE_RATE,
                            buffer_size: cpal::BufferSize::Fixed(BUFFER_SIZE),
                        },
                        move |data: &mut [f32], _info| {
                            // all this callback should do is pass the data from the last render and trigger the next render
                            let last_render_values = render_samples_copy.read().unwrap();

                            data.copy_from_slice(&last_render_values[..data.len()]);

                            frame_start += (data.len() as i32).div_euclid(NUM_CHANNELS as i32);
                            render_sender
                                .send(frame_start)
                                .expect("Could not ini the render of the next frame");
                        },
                        |error| {
                            panic!("{:?}", error);
                        },
                        Some(Duration::from_secs(10)),
                    )
                    .expect("Could not create output buffer");

                // keep two buffers, one that is playing and one that is pending

                // once the buffer is consumed, make it the primary buffer and consume from it
                // also start rendering another frame (the timing is crucial)

                // TODO: run the shader in a separate thread whose sole purpose is to update the circular buffer
                // TODO: use a 64x64 image buffer to capture the audio output, rendering at 11 fps

                output_stream.play().expect("Could not play");

                // Run for 3 seconds before closing.
                println!("Playing for 3 seconds... ");
                std::thread::sleep(std::time::Duration::from_secs(3));
            });

            // wait on a signal to process a frame
            //let mut samples_local = [0u8; RESULT_BUFFER_SIZE];

            while let Ok(new_frame_number) = render_receiver.recv() {
                frame_start_uniform.write().unwrap().as_mut_int32().unwrap()[0] = new_frame_number;

                rendering_loop.run().unwrap();

                // transform and write the samples to the shared buffer
                render_samples_copy
                    .write()
                    .unwrap()
                    .copy_from_slice(samples_data.read().unwrap().as_float32().unwrap());
            }

            Ok(RenderingLoop::new(gl, vec![]))
        },
        |_| Ok(()),
    )?;

    Ok(())
}
