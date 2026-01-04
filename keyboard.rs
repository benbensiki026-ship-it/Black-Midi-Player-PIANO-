use gtk::prelude::*;
use gtk::{DrawingArea, EventBox};
use cairo::Context;
use std::cell::RefCell;
use std::rc::Rc;

pub struct PianoKeyboard {
    pub widget: EventBox,
    pub drawing_area: DrawingArea,
    pub keys_pressed: Rc<RefCell<Vec<bool>>>,
    pub on_key_pressed: Rc<RefCell<Option<Box<dyn Fn(u8, u8)>>>>,
    pub on_key_released: Rc<RefCell<Option<Box<dyn Fn(u8)>>>>,
}

impl PianoKeyboard {
    pub fn new() -> Self {
        let keys_pressed = Rc::new(RefCell::new(vec![false; 128]));
        let on_key_pressed = Rc::new(RefCell::new(None));
        let on_key_released = Rc::new(RefCell::new(None));

        let drawing_area = DrawingArea::new();
        drawing_area.set_size_request(1400, 200);

        let widget = EventBox::new();
        widget.add(&drawing_area);
        widget.set_can_focus(true);

        // Drawing handler
        let keys_pressed_clone = keys_pressed.clone();
        drawing_area.connect_draw(move |_, cr| {
            let keys = keys_pressed_clone.borrow();
            Self::draw_keys(cr, &keys);
            Inhibit(false)
        });

        // Mouse events
        let keys_pressed_clone = keys_pressed.clone();
        let on_key_pressed_clone = on_key_pressed.clone();
        widget.connect_button_press_event(move |widget, event| {
            let (x, y) = event.position();
            if let Some((note, velocity)) = Self::get_note_at_pos(x, y) {
                let mut keys = keys_pressed_clone.borrow_mut();
                if !keys[note as usize] {
                    keys[note as usize] = true;
                    if let Some(ref callback) = *on_key_pressed_clone.borrow() {
                        callback(note, velocity);
                    }
                    widget.queue_draw();
                }
            }
            Inhibit(false)
        });

        let keys_pressed_clone = keys_pressed.clone();
        let on_key_released_clone = on_key_released.clone();
        widget.connect_button_release_event(move |widget, event| {
            let (x, _y) = event.position();
            // Find which white key
            if let Some(note) = Self::get_white_key_at_x(x) {
                let mut keys = keys_pressed_clone.borrow_mut();
                if keys[note as usize] {
                    keys[note as usize] = false;
                    if let Some(ref callback) = on_key_released_clone.borrow().as_ref() {
                        callback(note);
                    }
                    widget.queue_draw();
                }
            }
            Inhibit(false)
        });

        // Keyboard events
        let keys_pressed_clone = keys_pressed.clone();
        let on_key_pressed_clone = on_key_pressed.clone();
        let on_key_released_clone = on_key_released.clone();
        widget.connect_key_press_event(move |widget, key| {
            if let Some(note) = Self::key_to_note(key.keyval()) {
                let mut keys = keys_pressed_clone.borrow_mut();
                if !keys[note as usize] {
                    keys[note as usize] = true;
                    if let Some(ref callback) = on_key_pressed_clone.borrow().as_ref() {
                        callback(note, 100);
                    }
                    widget.queue_draw();
                }
            }
            Inhibit(false)
        });

        let keys_pressed_clone = keys_pressed.clone();
        let on_key_released_clone = on_key_released.clone();
        widget.connect_key_release_event(move |widget, key| {
            if let Some(note) = Self::key_to_note(key.keyval()) {
                let mut keys = keys_pressed_clone.borrow_mut();
                if keys[note as usize] {
                    keys[note as usize] = false;
                    if let Some(ref callback) = on_key_released_clone.borrow().as_ref() {
                        callback(note);
                    }
                    widget.queue_draw();
                }
            }
            Inhibit(false)
        });

        PianoKeyboard {
            widget,
            drawing_area,
            keys_pressed,
            on_key_pressed,
            on_key_released,
        }
    }

    fn draw_keys(cr: &Context, keys_pressed: &[bool]) {
        let width = 1400.0;
        let height = 200.0;
        let white_width = width / 52.0;
        let white_height = height;
        let black_width = white_width * 0.6;
        let black_height = white_height * 0.6;

        // White background
        cr.set_source_rgb(0.95, 0.95, 0.95);
        cr.rectangle(0.0, 0.0, width, height);
        cr.fill().unwrap();

        // Draw white keys (C to B, 52 white keys in MIDI range)
        for i in 0..52 {
            let x = i as f64 * white_width;
            let note = (12 + i) as usize; // Starting from C0 (note 12)

            if keys_pressed[note] {
                cr.set_source_rgb(0.8, 0.8, 0.8);
            } else {
                cr.set_source_rgb(1.0, 1.0, 1.0);
            }

            cr.rectangle(x, 0.0, white_width - 1.0, white_height);
            cr.fill().unwrap();

            // Border
            cr.set_source_rgb(0.2, 0.2, 0.2);
            cr.rectangle(x, 0.0, white_width - 1.0, white_height);
            cr.stroke().unwrap();
        }

        // Draw black keys
        for i in 0..51 {
            let white_note = 12 + i;
            let note_in_octave = white_note % 12;

            // Skip black keys at E-F and B-C boundaries
            if note_in_octave == 4 || note_in_octave == 11 {
                continue;
            }

            let black_note = if note_in_octave < 4 {
                white_note + 1
            } else {
                white_note + 1
            };

            if black_note >= 128 {
                continue;
            }

            let x = ((i + 1) as f64 * white_width) - (black_width / 2.0);
            let y = 0.0;

            if keys_pressed[black_note as usize] {
                cr.set_source_rgb(0.3, 0.3, 0.3);
            } else {
                cr.set_source_rgb(0.0, 0.0, 0.0);
            }

            cr.rectangle(x, y, black_width, black_height);
            cr.fill().unwrap();
        }
    }

    fn get_note_at_pos(x: f64, y: f64) -> Option<(u8, u8)> {
        let width = 1400.0;
        let white_width = width / 52.0;
        let black_height = 200.0 * 0.6;

        // Check black keys first
        for i in 0..51 {
            let white_note = 12 + i;
            let note_in_octave = white_note % 12;

            if note_in_octave == 4 || note_in_octave == 11 {
                continue;
            }

            let black_note = white_note + 1;
            let black_width = white_width * 0.6;
            let bx = ((i + 1) as f64 * white_width) - (black_width / 2.0);

            if x >= bx && x < bx + black_width && y < black_height {
                return Some((black_note as u8, 100));
            }
        }

        // Check white keys
        let white_idx = (x / white_width) as u8;
        if white_idx < 52 {
            Some((12 + white_idx, 100))
        } else {
            None
        }
    }

    fn get_white_key_at_x(x: f64) -> Option<u8> {
        let width = 1400.0;
        let white_width = width / 52.0;
        let white_idx = (x / white_width) as u8;

        if white_idx < 52 {
            Some(12 + white_idx)
        } else {
            None
        }
    }

    fn key_to_note(keyval: u32) -> Option<u8> {
        // Map keyboard to piano keys
        match keyval {
            gdk::keys::constants::z => Some(60), // C4
            gdk::keys::constants::x => Some(62), // D4
            gdk::keys::constants::c => Some(64), // E4
            gdk::keys::constants::v => Some(65), // F4
            gdk::keys::constants::b => Some(67), // G4
            gdk::keys::constants::n => Some(69), // A4
            gdk::keys::constants::m => Some(71), // B4
            gdk::keys::constants::a => Some(61), // C#4
            gdk::keys::constants::s => Some(63), // D#4
            gdk::keys::constants::d => Some(66), // F#4
            gdk::keys::constants::f => Some(68), // G#4
            gdk::keys::constants::g => Some(70), // A#4
            _ => None,
        }
    }

    pub fn set_on_key_pressed<F>(&self, callback: F)
    where
        F: Fn(u8, u8) + 'static,
    {
        *self.on_key_pressed.borrow_mut() = Some(Box::new(callback));
    }

    pub fn set_on_key_released<F>(&self, callback: F)
    where
        F: Fn(u8) + 'static,
    {
        *self.on_key_released.borrow_mut() = Some(Box::new(callback));
    }

    pub fn release_all_keys(&self) {
        let mut keys = self.keys_pressed.borrow_mut();
        for key in keys.iter_mut() {
            *key = false;
        }
        self.drawing_area.queue_draw();
    }
}
