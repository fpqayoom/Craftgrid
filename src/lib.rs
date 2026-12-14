mod saf;

use eframe::egui;
use gridcraft_engine::Session;
use gridcraft_ui_egui::{Services, SheetApp};
use winit::platform::android::activity::AndroidApp;

struct GridCraftApp {
    sheet: SheetApp,
}

impl eframe::App for GridCraftApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.sheet.raw_input_hook(ctx, raw);
        self.sheet.before_input(ctx);
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.sheet.logic(ctx);
        self.sheet.close_path(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.sheet.ui(ui);
    }
}

fn new_sheet(ctx: &egui::Context, services: Services) -> GridCraftApp {
    gridcraft_ui_egui::framework::install_headless(ctx);
    let mut session = Session::new();
    session.new_workbook();
    let mut sheet = SheetApp::new(session, services);
    SheetApp::setup_context(ctx, sheet.ui.dark);
    sheet.after_engine();
    GridCraftApp { sheet }
}

fn install_android_panic_hook() {
    std::panic::set_hook(Box::new(|panic| {
        let message = panic
            .payload()
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| panic.payload().downcast_ref::<String>().map(String::as_str))
            .unwrap_or("non-string panic payload");

        if let Some(location) = panic.location() {
            log::error!("GridCraft panic at {location}: {message}");
        } else {
            log::error!("GridCraft panic: {message}");
        }
    }));
}

#[unsafe(no_mangle)]
pub extern "C" fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    install_android_panic_hook();

    let services = saf::services(app.clone());
    let mut wgpu_options = eframe::egui_wgpu::WgpuConfiguration::default()
        .with_surface_config(eframe::egui_wgpu::SurfaceConfig::LOW_LATENCY);
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut wgpu_options.wgpu_setup {
        setup.instance_descriptor.backends =
            eframe::egui_wgpu::wgpu::Backends::VULKAN | eframe::egui_wgpu::wgpu::Backends::GL;
    }

    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options,
        ..Default::default()
    };

    if let Err(error) = eframe::run_native(
        "GridCraft",
        options,
        Box::new(move |creation| Ok(Box::new(new_sheet(&creation.egui_ctx, services)))),
    ) {
        log::error!("GridCraft Android failed to start: {error}");
    }
}
