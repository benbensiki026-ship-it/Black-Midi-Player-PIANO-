mod ffi;
mod keyboard;

use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box, Button, Orientation, Scale, ScaleType, Label,
    FileChooserDialog, ResponseType, FileChooserAction, glib,
};
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let app = Application::new(
        Some("com.example.piano"),
        Default::default(),
    );

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::new(app);
    window.set_title("Piano - MIDI Player & Synthesizer");
    window.set_default_size(1400, 600);
    window.set_resizable(true);

    // Main container
    let main_box = Box::new(Orientation::Vertical, 5);
    main_box.set_margin_start(10);
    main_box.set_margin_end(10);
    main_box.set_margin_top(10);
    main_box.set_margin_bottom(10);

    // Control panel
    let control_box = Box::new(Orientation::Horizontal, 5);

    // File chooser button
    let file_button = Button::with_label("Load MIDI File");
    control_box.append(&file_button);

    // Playback controls
    let play_button = Button::with_label("▶ Play");
    control_box.append(&play_button);

    let pause_button = Button::with_label("⏸ Pause");
    control_box.append(&pause_button);

    let stop_button = Button::with_label("⏹ Stop");
    control_box.append(&stop_button);

    // Volume control
    let volume_label = Label::new(Some("Volume:"));
    control_box.append(&volume_label);

    let volume_scale = Scale::with_range(
        Orientation::Horizontal,
        0.0,
        1.0,
        0.01,
    );
    volume_scale.set_draw_value(true);
    volume_scale.set_value(0.5);
    volume_scale.set_size_request(100, -1);
    control_box.append(&volume_scale);

    // Waveform selector
    let waveform_label = Label::new(Some("Wave:"));
    control_box.append(&waveform_label);

    let waveform_combo = gtk::ComboBoxText::new();
    waveform_combo.append(Some("0"), "Sine");
    waveform_combo.append(Some("1"), "Square");
    waveform_combo.append(Some("2"), "Triangle");
    waveform_combo.append(Some("3"), "Sawtooth");
    waveform_combo.set_active(Some(0));
    control_box.append(&waveform_combo);

    main_box.append(&control_box);

    // Status bar
    let status_label = Label::new(Some("Ready"));
    status_label.set_halign(gtk::Align::Start);
    main_box.append(&status_label);

    // Playback progress
    let progress_box = Box::new(Orientation::Horizontal, 5);
    let time_label = Label::new(Some("0:00"));
    progress_box.append(&time_label);

    let progress_scale = Scale::with_range(
        Orientation::Horizontal,
        0.0,
        100.0,
        1.0,
    );
    progress_scale.set_draw_value(true);
    progress_box.append(&progress_scale);

    let duration_label = Label::new(Some("0:00"));
    progress_box.append(&duration_label);

    main_box.append(&progress_box);

    // Piano keyboard
    let keyboard = keyboard::PianoKeyboard::new();
    main_box.append(&keyboard.widget);

    window.set_child(Some(&main_box));
    window.present();

    // Audio server (shared state)
    let audio_server = Rc::new(RefCell::new(ffi::AudioServer::new()));
    let audio_server_clone = audio_server.clone();

    // Start audio server
    audio_server_clone.borrow_mut().start();

    // File chooser
    let audio_server_clone = audio_server.clone();
    let status_label_clone = status_label.clone();
    let duration_label_clone = duration_label.clone();
    let progress_scale_clone = progress_scale.clone();

    file_button.connect_clicked(move |parent_window| {
        let dialog = FileChooserDialog::new(
            Some("Open MIDI File"),
            Some(parent_window),
            FileChooserAction::Open,
        );

        dialog.add_buttons(&[("Cancel", ResponseType::Cancel), ("Open", ResponseType::Accept)]);

        let audio_server_clone = audio_server_clone.clone();
        let status_label_clone = status_label_clone.clone();
        let duration_label_clone = duration_label_clone.clone();
        let progress_scale_clone = progress_scale_clone.clone();

        dialog.connect_response(move |dialog, response| {
            if response == ResponseType::Accept {
                if let Some(file) = dialog.file() {
                    if let Some(path) = file.path() {
                        let path_str = path.to_string_lossy().to_string();
                        audio_server_clone.borrow_mut().load_midi(&path_str);
                        
                        let duration = audio_server_clone.borrow().get_duration();
                        let duration_str = format!("{}:{:02}", duration / 60000, (duration / 1000) % 60);
                        duration_label_clone.set_text(&duration_str);
                        progress_scale_clone.set_range(0.0, duration as f64);
                        
                        status_label_clone.set_text(&format!("Loaded: {}", path_str));
                    }
                }
            }
            dialog.close();
        });

        dialog.present();
    });

    // Playback controls
    let audio_server_clone = audio_server.clone();
    play_button.connect_clicked(move |_| {
        audio_server_clone.borrow_mut().play();
    });

    let audio_server_clone = audio_server.clone();
    pause_button.connect_clicked(move |_| {
        audio_server_clone.borrow_mut().pause();
    });

    let audio_server_clone = audio_server.clone();
    let keyboard_clone = std::ptr::addr_of!(keyboard);
    stop_button.connect_clicked(move |_| {
        audio_server_clone.borrow_mut().stop_playback();
        unsafe { (*keyboard_clone).release_all_keys(); }
    });

    // Volume control
    let audio_server_clone = audio_server.clone();
    volume_scale.connect_value_changed(move |scale| {
        let volume = scale.value() as f32;
        audio_server_clone.borrow_mut().set_volume(volume);
    });

    // Waveform control
    let audio_server_clone = audio_server.clone();
    waveform_combo.connect_changed(move |combo| {
        if let Some(active_id) = combo.active_id() {
            if let Ok(waveform) = active_id.parse::<i32>() {
                // Note: need to expose this in audio server
                // audio_server_clone.borrow_mut().set_waveform(waveform);
            }
        }
    });

    // Keyboard events
    let audio_server_clone = audio_server.clone();
    keyboard.set_on_key_pressed(move |note, velocity| {
        audio_server_clone.borrow_mut().note_on(note, velocity);
    });

    let audio_server_clone = audio_server.clone();
    keyboard.set_on_key_released(move |note| {
        audio_server_clone.borrow_mut().note_off(note);
    });

    // Progress update timer
    let progress_scale_clone = progress_scale.clone();
    let time_label_clone = time_label.clone();
    let audio_server_clone = audio_server.clone();
    let play_button_clone = play_button.clone();

    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        let server = audio_server_clone.borrow();
        let current_time = server.get_current_time();
        let duration = server.get_duration();

        progress_scale_clone.set_value(current_time as f64);
        
        let time_str = format!(
            "{}:{:02}",
            current_time / 60000,
            (current_time / 1000) % 60
        );
        time_label_clone.set_text(&time_str);

        if current_time >= duration && duration > 0 {
            play_button_clone.set_label("▶ Play");
        }

        glib::Continue(true)
    });
}
