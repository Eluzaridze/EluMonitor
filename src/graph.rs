use gtk::cairo;
use gtk::prelude::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

const CAPACITY: usize = 90;

#[derive(Clone)]
struct Series {
    values: Rc<RefCell<VecDeque<f64>>>,
    color: (f64, f64, f64),
}

#[derive(Clone)]
pub struct Graph {
    pub area: gtk::DrawingArea,
    series: Vec<Series>,
    fixed_max: Option<f64>,
}

impl Graph {
    pub fn new(height: i32, fixed_max: Option<f64>, colors: &[(f64, f64, f64)]) -> Self {
        let area = gtk::DrawingArea::new();
        area.set_height_request(height);
        area.set_hexpand(true);
        area.add_css_class("graph");

        let series: Vec<Series> = colors
            .iter()
            .map(|&color| Series {
                values: Rc::new(RefCell::new(VecDeque::with_capacity(CAPACITY))),
                color,
            })
            .collect();

        let draw_series = series.clone();
        area.set_draw_func(move |area, cr, width, height| {
            draw(area, cr, width, height, &draw_series, fixed_max);
        });

        Self {
            area,
            series,
            fixed_max,
        }
    }

    pub fn push(&self, index: usize, value: f64) {
        let Some(series) = self.series.get(index) else {
            return;
        };
        let mut values = series.values.borrow_mut();
        if values.len() == CAPACITY {
            values.pop_front();
        }
        values.push_back(value.max(0.0));
        drop(values);
        self.area.queue_draw();
    }

    pub fn set_dimmed(&self, dimmed: bool) {
        self.area.set_opacity(if dimmed { 0.35 } else { 1.0 });
    }

    #[allow(dead_code)]
    pub fn max(&self) -> Option<f64> {
        self.fixed_max
    }
}

fn draw(
    area: &gtk::DrawingArea,
    cr: &cairo::Context,
    width: i32,
    height: i32,
    series: &[Series],
    fixed_max: Option<f64>,
) {
    if width <= 2 || height <= 2 {
        return;
    }

    let _ = area;

    let left = 1.0;
    let right = f64::from(width) - 1.0;
    let top = 8.0;
    let bottom = f64::from(height) - 6.0;
    let plot_height = (bottom - top).max(1.0);

    cr.set_line_width(1.0);
    cr.set_source_rgba(0.5, 0.5, 0.5, 0.16);
    for step in 0..=4 {
        let y = top + plot_height * f64::from(step) / 4.0;
        cr.move_to(left, y);
        cr.line_to(right, y);
        let _ = cr.stroke();
    }

    let auto_max = series
        .iter()
        .map(|item| item.values.borrow().iter().copied().fold(0.0_f64, f64::max))
        .fold(0.0_f64, f64::max);
    let maximum = fixed_max.unwrap_or(auto_max).max(1.0);

    let x_for = |index: usize, len: usize| {
        let offset = (CAPACITY.saturating_sub(len)) as f64;
        left + (offset + index as f64) / (CAPACITY.saturating_sub(1).max(1)) as f64 * (right - left)
    };
    let y_for = |value: f64| bottom - (value / maximum).clamp(0.0, 1.0) * plot_height;

    for item in series {
        let values = item.values.borrow();
        let len = values.len();
        if len == 0 {
            continue;
        }
        let (r, g, b) = item.color;

        cr.move_to(x_for(0, len), bottom);
        for (index, value) in values.iter().enumerate() {
            cr.line_to(x_for(index, len), y_for(*value));
        }
        cr.line_to(x_for(len - 1, len), bottom);
        cr.close_path();
        let gradient = cairo::LinearGradient::new(0.0, top, 0.0, bottom);
        gradient.add_color_stop_rgba(0.0, r, g, b, 0.38);
        gradient.add_color_stop_rgba(1.0, r, g, b, 0.02);
        let _ = cr.set_source(&gradient);
        let _ = cr.fill();

        cr.set_line_width(2.0);
        cr.set_line_join(cairo::LineJoin::Round);
        cr.set_line_cap(cairo::LineCap::Round);
        cr.set_source_rgba(r, g, b, 0.95);
        for (index, value) in values.iter().enumerate() {
            let x = x_for(index, len);
            let y = y_for(*value);
            if index == 0 {
                cr.move_to(x, y);
            } else {
                cr.line_to(x, y);
            }
        }
        let _ = cr.stroke();

        if let Some(last) = values.back() {
            cr.arc(
                x_for(len - 1, len),
                y_for(*last),
                2.6,
                0.0,
                std::f64::consts::TAU,
            );
            let _ = cr.fill();
        }
    }
}
