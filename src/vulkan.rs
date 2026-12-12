use anyhow::{anyhow, bail, Context, Result};
use ash::vk::{self, Handle};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::draw::{FrameGeom, Vert, MAX_VERTS};
use crate::game::{H, W};
use crate::text::Fonts;

const FRAMES: usize = 2;
const FONT_SIDE: u32 = 4096;

struct GpuImage {
    image: vk::Image,
    memory: vk::DeviceMemory,
    view: vk::ImageView,
    layout: vk::ImageLayout,
}

struct GpuBuffer {
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    size: u64,
}

pub struct Gpu {
    #[allow(dead_code)]
    entry: ash::Entry,
    instance: ash::Instance,
    surface_fn: ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,
    physical: vk::PhysicalDevice,
    device: ash::Device,
    queue: vk::Queue,
    swap_fn: ash::khr::swapchain::Device,
    swapchain: vk::SwapchainKHR,
    extent: vk::Extent2D,
    fallback: vk::Extent2D,
    swap_format: vk::Format,
    swap_images: Vec<vk::Image>,
    swap_views: Vec<vk::ImageView>,
    render_done: Vec<vk::Semaphore>,
    image_available: [vk::Semaphore; FRAMES],
    fences: [vk::Fence; FRAMES],
    cmds: [vk::CommandBuffer; FRAMES],
    pool: vk::CommandPool,
    frame: usize,
    scene_layout: vk::PipelineLayout,
    scene_pipe: vk::Pipeline,
    post_layout: vk::PipelineLayout,
    post_pipe: vk::Pipeline,
    set_layout_scene: vk::DescriptorSetLayout,
    set_layout_post: vk::DescriptorSetLayout,
    desc_pool: vk::DescriptorPool,
    scene_set: vk::DescriptorSet,
    post_set: vk::DescriptorSet,
    sampler: vk::Sampler,
    atlas: GpuImage,
    font: GpuImage,
    scene: GpuImage,
    scene_ready: bool,
    staging: GpuBuffer,
    staging_ptr: *mut u8,
    verts: [GpuBuffer; FRAMES],
    vert_ptr: [*mut u8; FRAMES],
    quads: [GpuBuffer; FRAMES],
    quad_ptr: [*mut u8; FRAMES],
}

impl Gpu {
    pub fn new(
        window: &winit::window::Window,
        atlas_w: u32,
        atlas_h: u32,
        atlas_pixels: &[u8],
        fonts: &mut Fonts,
    ) -> Result<Self> {
        let entry = unsafe { ash::Entry::load() }.context("无法加载系统 Vulkan 运行库，请检查显卡驱动和 Vulkan Loader")?;
        let display = window
            .display_handle()
            .map_err(|err| anyhow!("display handle: {err}"))?
            .as_raw();
        let window_handle = window
            .window_handle()
            .map_err(|err| anyhow!("window handle: {err}"))?
            .as_raw();
        let extensions = ash_window::enumerate_required_extensions(display)
            .map_err(|err| anyhow!("surface extensions: {err:?}"))?;
        let app = vk::ApplicationInfo::default()
            .application_name(c"diaoxie")
            .application_version(vk::make_api_version(0, 0, 1, 0))
            .engine_name(c"diaoxie")
            .api_version(vk::API_VERSION_1_3);
        let instance_info = vk::InstanceCreateInfo::default()
            .application_info(&app)
            .enabled_extension_names(extensions);
        let instance = unsafe { entry.create_instance(&instance_info, None) }.context("创建 Vulkan 实例失败，需要 Vulkan 1.3")?;
        let surface_fn = ash::khr::surface::Instance::new(&entry, &instance);
        let surface = unsafe {
            ash_window::create_surface(&entry, &instance, display, window_handle, None)
                .map_err(|err| anyhow!("创建表面失败: {err:?}"))?
        };
        let (physical, family) = pick_device(&instance, &surface_fn, surface)?;
        let mem_props = unsafe { instance.get_physical_device_memory_properties(physical) };
        let mut vulkan13 = vk::PhysicalDeviceVulkan13Features::default().dynamic_rendering(true);
        let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut vulkan13);
        let queue_prio = [1.0f32];
        let queue_info = vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family)
            .queue_priorities(&queue_prio);
        let device_ext = [ash::khr::swapchain::NAME.as_ptr()];
        let device_info = vk::DeviceCreateInfo::default()
            .push_next(&mut features)
            .queue_create_infos(std::slice::from_ref(&queue_info))
            .enabled_extension_names(&device_ext);
        let device = unsafe { instance.create_device(physical, &device_info, None) }.context("创建逻辑设备失败")?;
        let queue = unsafe { device.get_device_queue(family, 0) };
        let swap_fn = ash::khr::swapchain::Device::new(&instance, &device);

        let sampler = unsafe {
            device.create_sampler(
                &vk::SamplerCreateInfo::default()
                    .mag_filter(vk::Filter::LINEAR)
                    .min_filter(vk::Filter::LINEAR)
                    .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
                    .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .address_mode_w(vk::SamplerAddressMode::CLAMP_TO_EDGE)
                    .max_lod(1.0),
                None,
            )?
        };

        let scene_bindings = [
            sampler_binding(0),
            sampler_binding(1),
        ];
        let set_layout_scene = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&scene_bindings),
                None,
            )?
        };
        let post_bindings = [sampler_binding(0)];
        let set_layout_post = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default().bindings(&post_bindings),
                None,
            )?
        };
        let scene_push = vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::VERTEX)
            .offset(0)
            .size(32);
        let post_push = vk::PushConstantRange::default()
            .stage_flags(vk::ShaderStageFlags::FRAGMENT)
            .offset(0)
            .size(16);
        let scene_layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(std::slice::from_ref(&set_layout_scene))
                    .push_constant_ranges(std::slice::from_ref(&scene_push)),
                None,
            )?
        };
        let post_layout = unsafe {
            device.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(std::slice::from_ref(&set_layout_post))
                    .push_constant_ranges(std::slice::from_ref(&post_push)),
                None,
            )?
        };
        let scene_pipe = make_pipeline(
            &device,
            scene_layout,
            vk::Format::R8G8B8A8_UNORM,
            true,
            36,
            &scene_attrs(),
            &spv(include_bytes!(concat!(env!("OUT_DIR"), "/sprite.vert.spv"))),
            &spv(include_bytes!(concat!(env!("OUT_DIR"), "/sprite.frag.spv"))),
        )?;
        let swap_format = pick_format(&surface_fn, physical, surface)?;
        let post_pipe = make_pipeline(
            &device,
            post_layout,
            swap_format,
            false,
            16,
            &post_attrs(),
            &spv(include_bytes!(concat!(env!("OUT_DIR"), "/post.vert.spv"))),
            &spv(include_bytes!(concat!(env!("OUT_DIR"), "/post.frag.spv"))),
        )?;

        let pool_sizes = [vk::DescriptorPoolSize::default()
            .ty(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
            .descriptor_count(4)];
        let desc_pool = unsafe {
            device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default().max_sets(4).pool_sizes(&pool_sizes),
                None,
            )?
        };
        let layouts = [set_layout_scene, set_layout_post];
        let sets = unsafe {
            device.allocate_descriptor_sets(
                &vk::DescriptorSetAllocateInfo::default()
                    .descriptor_pool(desc_pool)
                    .set_layouts(&layouts),
            )?
        };

        let pool = unsafe {
            device.create_command_pool(
                &vk::CommandPoolCreateInfo::default()
                    .queue_family_index(family)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER),
                None,
            )?
        };
        let allocated = unsafe {
            device.allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(FRAMES as u32),
            )?
        };
        let cmds = [allocated[0], allocated[1]];
        let fence_info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
        let fences = [
            unsafe { device.create_fence(&fence_info, None)? },
            unsafe { device.create_fence(&fence_info, None)? },
        ];
        let image_available = [
            unsafe { device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)? },
            unsafe { device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)? },
        ];

        let font_bytes = (FONT_SIDE * FONT_SIDE * 4) as usize;
        if fonts.pixels.len() != font_bytes {
            bail!("font atlas size {}, expected {font_bytes}", fonts.pixels.len());
        }
        if atlas_pixels.len() != (atlas_w as usize) * (atlas_h as usize) * 4 {
            bail!("sprite atlas byte size does not match {atlas_w}x{atlas_h}");
        }
        let staging_size = (atlas_pixels.len().max(font_bytes)) as u64;
        let staging = create_buffer(
            &device,
            &mem_props,
            staging_size,
            vk::BufferUsageFlags::TRANSFER_SRC,
            vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT,
        )?;
        let staging_ptr = map_buffer(&device, &staging)?;
        let vert_size = (MAX_VERTS * std::mem::size_of::<Vert>()) as u64;
        let verts = [
            create_buffer(&device, &mem_props, vert_size, vk::BufferUsageFlags::VERTEX_BUFFER, host_flags())?,
            create_buffer(&device, &mem_props, vert_size, vk::BufferUsageFlags::VERTEX_BUFFER, host_flags())?,
        ];
        let quads = [
            create_buffer(&device, &mem_props, 256, vk::BufferUsageFlags::VERTEX_BUFFER, host_flags())?,
            create_buffer(&device, &mem_props, 256, vk::BufferUsageFlags::VERTEX_BUFFER, host_flags())?,
        ];
        let vert_ptr = [map_buffer(&device, &verts[0])?, map_buffer(&device, &verts[1])?];
        let quad_ptr = [map_buffer(&device, &quads[0])?, map_buffer(&device, &quads[1])?];

        let atlas = create_image(
            &device,
            &mem_props,
            atlas_w,
            atlas_h,
            vk::Format::R8G8B8A8_UNORM,
            vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED,
        )?;
        let font = create_image(
            &device,
            &mem_props,
            FONT_SIDE,
            FONT_SIDE,
            vk::Format::R8G8B8A8_UNORM,
            vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::SAMPLED,
        )?;
        let scene = create_image(
            &device,
            &mem_props,
            W as u32,
            H as u32,
            vk::Format::R8G8B8A8_UNORM,
            vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED,
        )?;

        let mut gpu = Self {
            entry,
            instance,
            surface_fn,
            surface,
            physical,
            device,
            queue,
            swap_fn,
            swapchain: vk::SwapchainKHR::null(),
            extent: vk::Extent2D::default(),
            fallback: vk::Extent2D::default(),
            swap_format,
            swap_images: Vec::new(),
            swap_views: Vec::new(),
            render_done: Vec::new(),
            image_available,
            fences,
            cmds,
            pool,
            frame: 0,
            scene_layout,
            scene_pipe,
            post_layout,
            post_pipe,
            set_layout_scene,
            set_layout_post,
            desc_pool,
            scene_set: sets[0],
            post_set: sets[1],
            sampler,
            atlas,
            font,
            scene,
            scene_ready: false,
            staging,
            staging_ptr,
            verts,
            vert_ptr,
            quads,
            quad_ptr,
        };
        let atlas_image = gpu.atlas.image;
        let font_image = gpu.font.image;
        gpu.upload_full(atlas_image, atlas_w, atlas_h, atlas_pixels)?;
        gpu.atlas.layout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
        gpu.upload_full(font_image, FONT_SIDE, FONT_SIDE, &fonts.pixels)?;
        gpu.font.layout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
        fonts.clear_dirty();
        gpu.write_descriptors();
        gpu.recreate()?;
        Ok(gpu)
    }

    pub fn hint_size(&mut self, width: u32, height: u32) {
        self.fallback = vk::Extent2D { width, height };
    }

    pub fn screen(&self) -> (f32, f32) {
        (self.extent.width as f32, self.extent.height as f32)
    }

    pub fn draw(&mut self, window: &winit::window::Window, geom: &FrameGeom, grade: [f32; 4], fonts: &mut Fonts) -> Result<()> {
        if self.extent.width == 0 || self.extent.height == 0 || self.swapchain.is_null() {
            self.recreate()?;
        }
        if self.extent.width == 0 || self.extent.height == 0 || self.swapchain.is_null() {
            return Ok(());
        }
        let frame = self.frame;
        unsafe { self.device.wait_for_fences(&[self.fences[frame]], true, u64::MAX)? };
        let upload_font = !fonts.dirty.is_empty();
        if upload_font {
            let other = (frame + 1) % FRAMES;
            unsafe { self.device.wait_for_fences(&[self.fences[other]], true, u64::MAX)? };
        }
        let acquire = unsafe {
            self.swap_fn.acquire_next_image(
                self.swapchain,
                u64::MAX,
                self.image_available[frame],
                vk::Fence::null(),
            )
        };
        let (index, suboptimal) = match acquire {
            Ok(pair) => pair,
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.recreate()?;
                return Ok(());
            }
            Err(err) => return Err(err.into()),
        };
        let index = index as usize;
        unsafe { self.device.reset_fences(&[self.fences[frame]])? };

        let bytes = bytemuck::cast_slice(&geom.verts);
        if bytes.len() as u64 > self.verts[frame].size {
            bail!("vertex buffer overflow");
        }
        if !bytes.is_empty() {
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), self.vert_ptr[frame], bytes.len());
            }
        }
        let quad = letterbox(self.extent.width as f32, self.extent.height as f32);
        let quad_bytes = bytemuck::cast_slice(&quad);
        unsafe {
            std::ptr::copy_nonoverlapping(quad_bytes.as_ptr(), self.quad_ptr[frame], quad_bytes.len());
        }

        let cmd = self.cmds[frame];
        unsafe {
            self.device
                .reset_command_buffer(cmd, vk::CommandBufferResetFlags::empty())?;
            self.device.begin_command_buffer(
                cmd,
                &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
        }
        if upload_font {
            self.record_font_dirty(cmd, fonts)?;
            fonts.clear_dirty();
        }
        self.record_scene(cmd, geom)?;
        self.record_post(cmd, index, grade)?;
        unsafe { self.device.end_command_buffer(cmd)? };

        let wait = [self.image_available[frame]];
        let signal = [self.render_done[index]];
        let stages = [vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT];
        let buffers = [cmd];
        let submit = vk::SubmitInfo::default()
            .wait_semaphores(&wait)
            .wait_dst_stage_mask(&stages)
            .command_buffers(&buffers)
            .signal_semaphores(&signal);
        unsafe { self.device.queue_submit(self.queue, &[submit], self.fences[frame])? };

        let indices = [index as u32];
        let swaps = [self.swapchain];
        let present = vk::PresentInfoKHR::default()
            .wait_semaphores(&signal)
            .swapchains(&swaps)
            .image_indices(&indices);
        window.pre_present_notify();
        let present_result = unsafe { self.swap_fn.queue_present(self.queue, &present) };
        self.frame = (frame + 1) % FRAMES;
        match present_result {
            Ok(false) if !suboptimal => Ok(()),
            Ok(_) | Err(vk::Result::ERROR_OUT_OF_DATE_KHR) | Err(vk::Result::SUBOPTIMAL_KHR) => {
                self.recreate()?;
                Ok(())
            }
            Err(err) => Err(err.into()),
        }
    }

    pub fn recreate(&mut self) -> Result<()> {
        unsafe { self.device.device_wait_idle()? };
        let caps = unsafe {
            self.surface_fn
                .get_physical_device_surface_capabilities(self.physical, self.surface)?
        };
        let extent = choose_extent(&caps, self.fallback);
        self.extent = extent;
        if extent.width == 0 || extent.height == 0 {
            return Ok(());
        }
        for view in self.swap_views.drain(..) {
            unsafe { self.device.destroy_image_view(view, None) };
        }
        for sem in self.render_done.drain(..) {
            unsafe { self.device.destroy_semaphore(sem, None) };
        }
        let present = vk::PresentModeKHR::FIFO;
        let mut count = caps.min_image_count + 1;
        if caps.max_image_count > 0 {
            count = count.min(caps.max_image_count);
        }
        let alpha = [
            vk::CompositeAlphaFlagsKHR::OPAQUE,
            vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED,
            vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED,
            vk::CompositeAlphaFlagsKHR::INHERIT,
        ]
        .into_iter()
        .find(|mode| caps.supported_composite_alpha.contains(*mode))
        .context("窗口没有可用的 Vulkan 合成模式")?;
        let old = self.swapchain;
        let info = vk::SwapchainCreateInfoKHR::default()
            .surface(self.surface)
            .min_image_count(count)
            .image_format(self.swap_format)
            .image_color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
            .image_extent(extent)
            .image_array_layers(1)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(caps.current_transform)
            .composite_alpha(alpha)
            .present_mode(present)
            .clipped(true)
            .old_swapchain(old);
        self.swapchain = unsafe { self.swap_fn.create_swapchain(&info, None)? };
        if !old.is_null() {
            unsafe { self.swap_fn.destroy_swapchain(old, None) };
        }
        self.swap_images = unsafe { self.swap_fn.get_swapchain_images(self.swapchain)? };
        self.swap_views = self
            .swap_images
            .iter()
            .map(|image| {
                image_view(&self.device, *image, self.swap_format)
            })
            .collect::<Result<Vec<_>>>()?;
        self.render_done = (0..self.swap_images.len())
            .map(|_| {
                Ok(unsafe { self.device.create_semaphore(&vk::SemaphoreCreateInfo::default(), None)? })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(())
    }

    fn write_descriptors(&self) {
        let infos = [
            image_info(self.sampler, self.atlas.view),
            image_info(self.sampler, self.font.view),
            image_info(self.sampler, self.scene.view),
        ];
        let writes = [
            vk::WriteDescriptorSet::default()
                .dst_set(self.scene_set)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .image_info(&infos[0..1]),
            vk::WriteDescriptorSet::default()
                .dst_set(self.scene_set)
                .dst_binding(1)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .image_info(&infos[1..2]),
            vk::WriteDescriptorSet::default()
                .dst_set(self.post_set)
                .dst_binding(0)
                .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
                .image_info(&infos[2..3]),
        ];
        unsafe { self.device.update_descriptor_sets(&writes, &[]) };
    }

    fn upload_full(&self, image: vk::Image, width: u32, height: u32, pixels: &[u8]) -> Result<()> {
        let bytes = (width as usize) * (height as usize) * 4;
        if pixels.len() < bytes || bytes as u64 > self.staging.size {
            bail!("upload larger than staging buffer");
        }
        unsafe {
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), self.staging_ptr, bytes);
            self.device.reset_fences(&[self.fences[0]])?;
            self.device
                .reset_command_buffer(self.cmds[0], vk::CommandBufferResetFlags::empty())?;
            self.device.begin_command_buffer(
                self.cmds[0],
                &vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )?;
        }
        let cmd = self.cmds[0];
        barrier(
            &self.device,
            cmd,
            image,
            vk::ImageLayout::UNDEFINED,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::TRANSFER,
            vk::AccessFlags::empty(),
            vk::AccessFlags::TRANSFER_WRITE,
        );
        let region = vk::BufferImageCopy::default()
            .buffer_offset(0)
            .image_subresource(color_layers())
            .image_extent(vk::Extent3D { width, height, depth: 1 });
        unsafe {
            self.device.cmd_copy_buffer_to_image(
                cmd,
                self.staging.buffer,
                image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &[region],
            );
        }
        barrier(
            &self.device,
            cmd,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::AccessFlags::TRANSFER_WRITE,
            vk::AccessFlags::SHADER_READ,
        );
        unsafe {
            self.device.end_command_buffer(cmd)?;
            let buffers = [cmd];
            let submit = vk::SubmitInfo::default().command_buffers(&buffers);
            self.device.queue_submit(self.queue, &[submit], self.fences[0])?;
            self.device.wait_for_fences(&[self.fences[0]], true, u64::MAX)?;
        }
        Ok(())
    }

    fn record_font_dirty(&mut self, cmd: vk::CommandBuffer, fonts: &Fonts) -> Result<()> {
        let mut offset = 0u64;
        let mut regions = Vec::with_capacity(fonts.dirty.len());
        for rect in &fonts.dirty {
            if rect.w == 0 || rect.h == 0 {
                continue;
            }
            let tight = (rect.w as u64) * (rect.h as u64) * 4;
            if offset + tight > self.staging.size {
                break;
            }
            for row in 0..rect.h {
                let src = (((rect.y + row) * FONT_SIDE + rect.x) * 4) as usize;
                let dst = (offset as usize) + (row * rect.w * 4) as usize;
                let n = (rect.w * 4) as usize;
                unsafe {
                    std::ptr::copy_nonoverlapping(fonts.pixels[src..src + n].as_ptr(), self.staging_ptr.add(dst), n);
                }
            }
            regions.push(
                vk::BufferImageCopy::default()
                    .buffer_offset(offset)
                    .buffer_row_length(rect.w)
                    .buffer_image_height(rect.h)
                    .image_subresource(color_layers())
                    .image_offset(vk::Offset3D { x: rect.x as i32, y: rect.y as i32, z: 0 })
                    .image_extent(vk::Extent3D { width: rect.w, height: rect.h, depth: 1 }),
            );
            offset += tight;
        }
        if regions.is_empty() {
            return Ok(());
        }
        barrier(
            &self.device,
            cmd,
            self.font.image,
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::PipelineStageFlags::TRANSFER,
            vk::AccessFlags::SHADER_READ,
            vk::AccessFlags::TRANSFER_WRITE,
        );
        unsafe {
            self.device.cmd_copy_buffer_to_image(
                cmd,
                self.staging.buffer,
                self.font.image,
                vk::ImageLayout::TRANSFER_DST_OPTIMAL,
                &regions,
            );
        }
        barrier(
            &self.device,
            cmd,
            self.font.image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::AccessFlags::TRANSFER_WRITE,
            vk::AccessFlags::SHADER_READ,
        );
        self.font.layout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
        Ok(())
    }

    fn record_scene(&mut self, cmd: vk::CommandBuffer, geom: &FrameGeom) -> Result<()> {
        let old = if self.scene_ready {
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL
        } else {
            vk::ImageLayout::UNDEFINED
        };
        let src_stage = if self.scene_ready {
            vk::PipelineStageFlags::FRAGMENT_SHADER
        } else {
            vk::PipelineStageFlags::TOP_OF_PIPE
        };
        let src_access = if self.scene_ready {
            vk::AccessFlags::SHADER_READ
        } else {
            vk::AccessFlags::empty()
        };
        barrier(
            &self.device,
            cmd,
            self.scene.image,
            old,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            src_stage,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            src_access,
            vk::AccessFlags::COLOR_ATTACHMENT_READ | vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
        );
        let load = if self.scene_ready {
            vk::AttachmentLoadOp::LOAD
        } else {
            vk::AttachmentLoadOp::CLEAR
        };
        let clear = vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.0, 0x22 as f32 / 255.0, 0x44 as f32 / 255.0, 1.0],
            },
        };
        let attachment = vk::RenderingAttachmentInfo::default()
            .image_view(self.scene.view)
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(load)
            .store_op(vk::AttachmentStoreOp::STORE)
            .clear_value(clear);
        let rendering = vk::RenderingInfo::default()
            .render_area(vk::Rect2D {
                offset: vk::Offset2D::default(),
                extent: vk::Extent2D { width: W as u32, height: H as u32 },
            })
            .layer_count(1)
            .color_attachments(std::slice::from_ref(&attachment));
        unsafe {
            self.device.cmd_begin_rendering(cmd, &rendering);
            let viewport = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: W,
                height: H,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let scissor = vk::Rect2D {
                offset: vk::Offset2D::default(),
                extent: vk::Extent2D { width: W as u32, height: H as u32 },
            };
            self.device.cmd_set_viewport(cmd, 0, &[viewport]);
            self.device.cmd_set_scissor(cmd, 0, &[scissor]);
            self.device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, self.scene_pipe);
            self.device.cmd_bind_descriptor_sets(
                cmd,
                vk::PipelineBindPoint::GRAPHICS,
                self.scene_layout,
                0,
                &[self.scene_set],
                &[],
            );
            self.device.cmd_bind_vertex_buffers(cmd, 0, &[self.verts[self.frame].buffer], &[0]);
            for call in &geom.calls {
                if call.count == 0 {
                    continue;
                }
                let pc = [
                    W,
                    H,
                    call.shake[0],
                    call.shake[1],
                    call.clip_mode,
                    call.clip_e,
                    0.0,
                    0.0,
                ];
                self.device.cmd_push_constants(
                    cmd,
                    self.scene_layout,
                    vk::ShaderStageFlags::VERTEX,
                    0,
                    bytemuck::bytes_of(&pc),
                );
                self.device.cmd_draw(cmd, call.count, 1, call.first, 0);
            }
            self.device.cmd_end_rendering(cmd);
        }
        barrier(
            &self.device,
            cmd,
            self.scene.image,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::AccessFlags::SHADER_READ,
        );
        self.scene.layout = vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL;
        self.scene_ready = true;
        Ok(())
    }

    fn record_post(&self, cmd: vk::CommandBuffer, index: usize, grade: [f32; 4]) -> Result<()> {
        let image = self.swap_images[index];
        barrier(
            &self.device,
            cmd,
            image,
            vk::ImageLayout::UNDEFINED,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::AccessFlags::empty(),
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
        );
        let clear = vk::ClearValue {
            color: vk::ClearColorValue { float32: [0.0, 0.0, 0.0, 1.0] },
        };
        let attachment = vk::RenderingAttachmentInfo::default()
            .image_view(self.swap_views[index])
            .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
            .load_op(vk::AttachmentLoadOp::CLEAR)
            .store_op(vk::AttachmentStoreOp::STORE)
            .clear_value(clear);
        let rendering = vk::RenderingInfo::default()
            .render_area(vk::Rect2D {
                offset: vk::Offset2D::default(),
                extent: self.extent,
            })
            .layer_count(1)
            .color_attachments(std::slice::from_ref(&attachment));
        unsafe {
            self.device.cmd_begin_rendering(cmd, &rendering);
            let viewport = vk::Viewport {
                x: 0.0,
                y: 0.0,
                width: self.extent.width as f32,
                height: self.extent.height as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let scissor = vk::Rect2D {
                offset: vk::Offset2D::default(),
                extent: self.extent,
            };
            self.device.cmd_set_viewport(cmd, 0, &[viewport]);
            self.device.cmd_set_scissor(cmd, 0, &[scissor]);
            self.device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, self.post_pipe);
            self.device.cmd_bind_descriptor_sets(
                cmd,
                vk::PipelineBindPoint::GRAPHICS,
                self.post_layout,
                0,
                &[self.post_set],
                &[],
            );
            self.device
                .cmd_bind_vertex_buffers(cmd, 0, &[self.quads[self.frame].buffer], &[0]);
            self.device.cmd_push_constants(
                cmd,
                self.post_layout,
                vk::ShaderStageFlags::FRAGMENT,
                0,
                bytemuck::bytes_of(&grade),
            );
            self.device.cmd_draw(cmd, 6, 1, 0, 0);
            self.device.cmd_end_rendering(cmd);
        }
        barrier(
            &self.device,
            cmd,
            image,
            vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            vk::ImageLayout::PRESENT_SRC_KHR,
            vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
            vk::PipelineStageFlags::BOTTOM_OF_PIPE,
            vk::AccessFlags::COLOR_ATTACHMENT_WRITE,
            vk::AccessFlags::empty(),
        );
        Ok(())
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            let _ = self.device.device_wait_idle();
            for ptr in self.vert_ptr.into_iter().chain(self.quad_ptr).chain(std::iter::once(self.staging_ptr)) {
                if !ptr.is_null() {
                    // unmap via the owning buffer below
                }
            }
            unmap(&self.device, &self.staging);
            for buffer in self.verts.iter().chain(self.quads.iter()) {
                unmap(&self.device, buffer);
                destroy_buffer(&self.device, buffer);
            }
            destroy_buffer(&self.device, &self.staging);
            destroy_image(&self.device, &self.atlas);
            destroy_image(&self.device, &self.font);
            destroy_image(&self.device, &self.scene);
            for view in &self.swap_views {
                self.device.destroy_image_view(*view, None);
            }
            for sem in self.render_done.iter().copied().chain(self.image_available) {
                self.device.destroy_semaphore(sem, None);
            }
            for fence in self.fences {
                self.device.destroy_fence(fence, None);
            }
            self.device.destroy_command_pool(self.pool, None);
            self.device.destroy_pipeline(self.scene_pipe, None);
            self.device.destroy_pipeline(self.post_pipe, None);
            self.device.destroy_pipeline_layout(self.scene_layout, None);
            self.device.destroy_pipeline_layout(self.post_layout, None);
            self.device.destroy_descriptor_pool(self.desc_pool, None);
            self.device.destroy_descriptor_set_layout(self.set_layout_scene, None);
            self.device.destroy_descriptor_set_layout(self.set_layout_post, None);
            self.device.destroy_sampler(self.sampler, None);
            if !self.swapchain.is_null() {
                self.swap_fn.destroy_swapchain(self.swapchain, None);
            }
            self.surface_fn.destroy_surface(self.surface, None);
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
        }
    }
}

fn pick_device(
    instance: &ash::Instance,
    surface_fn: &ash::khr::surface::Instance,
    surface: vk::SurfaceKHR,
) -> Result<(vk::PhysicalDevice, u32)> {
    let devices = unsafe { instance.enumerate_physical_devices()? };
    let mut best: Option<(vk::PhysicalDevice, u32, i32)> = None;
    for device in devices {
        let props = unsafe { instance.get_physical_device_properties(device) };
        if props.api_version < vk::API_VERSION_1_3 {
            continue;
        }
        let mut vulkan13 = vk::PhysicalDeviceVulkan13Features::default();
        let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut vulkan13);
        unsafe { instance.get_physical_device_features2(device, &mut features) };
        if vulkan13.dynamic_rendering == vk::FALSE {
            continue;
        }
        let queues = unsafe { instance.get_physical_device_queue_family_properties(device) };
        let Some(family) = queues.iter().enumerate().find_map(|(i, queue)| {
            if !queue.queue_flags.contains(vk::QueueFlags::GRAPHICS) {
                return None;
            }
            let supports = unsafe {
                surface_fn.get_physical_device_surface_support(device, i as u32, surface)
            }
            .ok()?;
            supports.then_some(i as u32)
        }) else {
            continue;
        };
        let score = match props.device_type {
            vk::PhysicalDeviceType::DISCRETE_GPU => 3,
            vk::PhysicalDeviceType::INTEGRATED_GPU => 2,
            _ => 1,
        };
        if best.map(|(_, _, prev)| score > prev).unwrap_or(true) {
            best = Some((device, family, score));
        }
    }
    best.map(|(device, family, _)| (device, family))
        .ok_or_else(|| anyhow!("没有支持 Vulkan 1.3 动态渲染的显卡"))
}

fn pick_format(
    surface_fn: &ash::khr::surface::Instance,
    physical: vk::PhysicalDevice,
    surface: vk::SurfaceKHR,
) -> Result<vk::Format> {
    let formats = unsafe { surface_fn.get_physical_device_surface_formats(physical, surface)? };
    let preferred = [
        vk::Format::B8G8R8A8_UNORM,
        vk::Format::B8G8R8A8_SRGB,
        vk::Format::R8G8B8A8_UNORM,
        vk::Format::R8G8B8A8_SRGB,
    ];
    for want in preferred {
        if formats.iter().any(|fmt| {
            fmt.format == want && fmt.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
                || fmt.format == vk::Format::UNDEFINED
        }) {
            if formats.iter().any(|fmt| fmt.format == vk::Format::UNDEFINED) {
                return Ok(vk::Format::B8G8R8A8_UNORM);
            }
            if formats.iter().any(|fmt| fmt.format == want && fmt.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR)
            {
                return Ok(want);
            }
        }
    }
    formats
        .first()
        .map(|fmt| fmt.format)
        .ok_or_else(|| anyhow!("表面没有可用的像素格式"))
}

fn choose_extent(caps: &vk::SurfaceCapabilitiesKHR, fallback: vk::Extent2D) -> vk::Extent2D {
    if caps.current_extent.width != u32::MAX {
        return caps.current_extent;
    }
    vk::Extent2D {
        width: fallback.width.clamp(caps.min_image_extent.width, caps.max_image_extent.width),
        height: fallback.height.clamp(caps.min_image_extent.height, caps.max_image_extent.height),
    }
}

fn sampler_binding(binding: u32) -> vk::DescriptorSetLayoutBinding<'static> {
    vk::DescriptorSetLayoutBinding::default()
        .binding(binding)
        .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::FRAGMENT)
}

fn scene_attrs() -> [vk::VertexInputAttributeDescription; 4] {
    [
        attr(0, vk::Format::R32G32_SFLOAT, 0),
        attr(1, vk::Format::R32G32_SFLOAT, 8),
        attr(2, vk::Format::R32G32B32A32_SFLOAT, 16),
        attr(3, vk::Format::R32_SFLOAT, 32),
    ]
}

fn post_attrs() -> [vk::VertexInputAttributeDescription; 2] {
    [
        attr(0, vk::Format::R32G32_SFLOAT, 0),
        attr(1, vk::Format::R32G32_SFLOAT, 8),
    ]
}

fn attr(location: u32, format: vk::Format, offset: u32) -> vk::VertexInputAttributeDescription {
    vk::VertexInputAttributeDescription {
        location,
        binding: 0,
        format,
        offset,
    }
}

fn make_pipeline(
    device: &ash::Device,
    layout: vk::PipelineLayout,
    format: vk::Format,
    blend: bool,
    stride: u32,
    attrs: &[vk::VertexInputAttributeDescription],
    vert: &[u32],
    frag: &[u32],
) -> Result<vk::Pipeline> {
    let vert_mod = shader(device, vert)?;
    let frag_mod = shader(device, frag)?;
    let stages = [
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::VERTEX)
            .module(vert_mod)
            .name(c"main"),
        vk::PipelineShaderStageCreateInfo::default()
            .stage(vk::ShaderStageFlags::FRAGMENT)
            .module(frag_mod)
            .name(c"main"),
    ];
    let binding = vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride(stride)
        .input_rate(vk::VertexInputRate::VERTEX);
    let vertex = vk::PipelineVertexInputStateCreateInfo::default()
        .vertex_binding_descriptions(std::slice::from_ref(&binding))
        .vertex_attribute_descriptions(attrs);
    let input = vk::PipelineInputAssemblyStateCreateInfo::default()
        .topology(vk::PrimitiveTopology::TRIANGLE_LIST);
    let viewport = vk::PipelineViewportStateCreateInfo::default().viewport_count(1).scissor_count(1);
    let raster = vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.0);
    let multisample = vk::PipelineMultisampleStateCreateInfo::default()
        .rasterization_samples(vk::SampleCountFlags::TYPE_1);
    let blend_state = if blend {
        vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(true)
            .src_color_blend_factor(vk::BlendFactor::ONE)
            .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .color_blend_op(vk::BlendOp::ADD)
            .src_alpha_blend_factor(vk::BlendFactor::ONE)
            .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
            .alpha_blend_op(vk::BlendOp::ADD)
            .color_write_mask(vk::ColorComponentFlags::RGBA)
    } else {
        vk::PipelineColorBlendAttachmentState::default()
            .blend_enable(false)
            .color_write_mask(vk::ColorComponentFlags::RGBA)
    };
    let blend_info = vk::PipelineColorBlendStateCreateInfo::default()
        .attachments(std::slice::from_ref(&blend_state));
    let dynamic = [vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR];
    let dynamic_info = vk::PipelineDynamicStateCreateInfo::default().dynamic_states(&dynamic);
    let mut rendering = vk::PipelineRenderingCreateInfo::default()
        .color_attachment_formats(std::slice::from_ref(&format));
    let info = vk::GraphicsPipelineCreateInfo::default()
        .push_next(&mut rendering)
        .stages(&stages)
        .vertex_input_state(&vertex)
        .input_assembly_state(&input)
        .viewport_state(&viewport)
        .rasterization_state(&raster)
        .multisample_state(&multisample)
        .color_blend_state(&blend_info)
        .dynamic_state(&dynamic_info)
        .layout(layout);
    let pipelines = unsafe { device.create_graphics_pipelines(vk::PipelineCache::null(), &[info], None) }
        .map_err(|(_, err)| anyhow!("创建管线失败: {err}"))?;
    unsafe {
        device.destroy_shader_module(vert_mod, None);
        device.destroy_shader_module(frag_mod, None);
    }
    pipelines.into_iter().next().ok_or_else(|| anyhow!("管线结果为空"))
}

fn shader(device: &ash::Device, code: &[u32]) -> Result<vk::ShaderModule> {
    let info = vk::ShaderModuleCreateInfo::default().code(code);
    Ok(unsafe { device.create_shader_module(&info, None)? })
}

fn spv(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks_exact(4)
        .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
        .collect()
}

fn host_flags() -> vk::MemoryPropertyFlags {
    vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT
}

fn create_buffer(
    device: &ash::Device,
    props: &vk::PhysicalDeviceMemoryProperties,
    size: u64,
    usage: vk::BufferUsageFlags,
    flags: vk::MemoryPropertyFlags,
) -> Result<GpuBuffer> {
    let buffer = unsafe {
        device.create_buffer(
            &vk::BufferCreateInfo::default()
                .size(size)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE),
            None,
        )?
    };
    let req = unsafe { device.get_buffer_memory_requirements(buffer) };
    let memory = allocate(device, props, req, flags)?;
    unsafe { device.bind_buffer_memory(buffer, memory, 0)? };
    Ok(GpuBuffer { buffer, memory, size })
}

fn create_image(
    device: &ash::Device,
    props: &vk::PhysicalDeviceMemoryProperties,
    width: u32,
    height: u32,
    format: vk::Format,
    usage: vk::ImageUsageFlags,
) -> Result<GpuImage> {
    let image = unsafe {
        device.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(format)
                .extent(vk::Extent3D { width, height, depth: 1 })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(usage)
                .sharing_mode(vk::SharingMode::EXCLUSIVE)
                .initial_layout(vk::ImageLayout::UNDEFINED),
            None,
        )?
    };
    let req = unsafe { device.get_image_memory_requirements(image) };
    let memory = allocate(device, props, req, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;
    unsafe { device.bind_image_memory(image, memory, 0)? };
    let view = image_view(device, image, format)?;
    Ok(GpuImage {
        image,
        memory,
        view,
        layout: vk::ImageLayout::UNDEFINED,
    })
}

fn image_view(device: &ash::Device, image: vk::Image, format: vk::Format) -> Result<vk::ImageView> {
    Ok(unsafe {
        device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(format)
                .subresource_range(color_range()),
            None,
        )?
    })
}

fn allocate(
    device: &ash::Device,
    props: &vk::PhysicalDeviceMemoryProperties,
    req: vk::MemoryRequirements,
    flags: vk::MemoryPropertyFlags,
) -> Result<vk::DeviceMemory> {
    let index = memory_type(props, req.memory_type_bits, flags)
        .ok_or_else(|| anyhow!("找不到内存类型 {flags:?}"))?;
    Ok(unsafe {
        device.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(req.size)
                .memory_type_index(index),
            None,
        )?
    })
}

fn memory_type(props: &vk::PhysicalDeviceMemoryProperties, bits: u32, flags: vk::MemoryPropertyFlags) -> Option<u32> {
    (0..props.memory_type_count).find(|&i| {
        bits & (1 << i) != 0 && props.memory_types[i as usize].property_flags.contains(flags)
    })
}

fn map_buffer(device: &ash::Device, buffer: &GpuBuffer) -> Result<*mut u8> {
    let ptr = unsafe { device.map_memory(buffer.memory, 0, buffer.size, vk::MemoryMapFlags::empty())? };
    Ok(ptr as *mut u8)
}

fn unmap(device: &ash::Device, buffer: &GpuBuffer) {
    unsafe { device.unmap_memory(buffer.memory) };
}

fn destroy_buffer(device: &ash::Device, buffer: &GpuBuffer) {
    unsafe {
        device.destroy_buffer(buffer.buffer, None);
        device.free_memory(buffer.memory, None);
    }
}

fn destroy_image(device: &ash::Device, image: &GpuImage) {
    unsafe {
        device.destroy_image_view(image.view, None);
        device.destroy_image(image.image, None);
        device.free_memory(image.memory, None);
    }
}

fn image_info(sampler: vk::Sampler, view: vk::ImageView) -> vk::DescriptorImageInfo {
    vk::DescriptorImageInfo::default()
        .sampler(sampler)
        .image_view(view)
        .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL)
}

fn color_range() -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(1)
        .layer_count(1)
}

fn color_layers() -> vk::ImageSubresourceLayers {
    vk::ImageSubresourceLayers::default()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .layer_count(1)
}

fn barrier(
    device: &ash::Device,
    cmd: vk::CommandBuffer,
    image: vk::Image,
    old: vk::ImageLayout,
    new: vk::ImageLayout,
    src_stage: vk::PipelineStageFlags,
    dst_stage: vk::PipelineStageFlags,
    src_access: vk::AccessFlags,
    dst_access: vk::AccessFlags,
) {
    let barrier = vk::ImageMemoryBarrier::default()
        .src_access_mask(src_access)
        .dst_access_mask(dst_access)
        .old_layout(old)
        .new_layout(new)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .image(image)
        .subresource_range(color_range());
    unsafe {
        device.cmd_pipeline_barrier(cmd, src_stage, dst_stage, vk::DependencyFlags::empty(), &[], &[], &[barrier]);
    }
}

fn letterbox(win_w: f32, win_h: f32) -> [[f32; 4]; 6] {
    if win_w < 1.0 || win_h < 1.0 {
        return [[0.0; 4]; 6];
    }
    let scale = (win_w / W).min(win_h / H);
    let dw = W * scale;
    let dh = H * scale;
    let ox = (win_w - dw) * 0.5;
    let oy = (win_h - dh) * 0.5;
    let x0 = ox / win_w * 2.0 - 1.0;
    let x1 = (ox + dw) / win_w * 2.0 - 1.0;
    let y0 = oy / win_h * 2.0 - 1.0;
    let y1 = (oy + dh) / win_h * 2.0 - 1.0;
    let tl = [x0, y0, 0.0, 0.0];
    let tr = [x1, y0, 1.0, 0.0];
    let br = [x1, y1, 1.0, 1.0];
    let bl = [x0, y1, 0.0, 1.0];
    [tl, tr, br, tl, br, bl]
}
