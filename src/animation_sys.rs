// Module to handle animations.
//
// Provides a generalized animation system that can be used for any kind
// of draw call that needs to take place over time. This module should be
// called instead of direct macroquad draw functions for animated objects.
//
// See animation_sys.md for docs.

use macroquad::prelude::*;
use std::collections::VecDeque;
use std::time::Instant;

/// The status of an animation
pub enum AnimationStatus {
    /// Animation is currently active
    Active,
    /// Animation has completed and should be removed
    Completed,
}

/// A generic value that can be animated over time
pub struct AnimatedValue<T> {
    /// Starting value
    pub start: T,
    /// Ending value
    pub end: T,
}

/// Trait for types that can be interpolated
pub trait Interpolate {
    /// Interpolate between self and other using a factor between 0.0 and 1.0
    fn interpolate(&self, other: &Self, t: f32) -> Self;
}

impl Interpolate for f32 {
    fn interpolate(&self, other: &Self, t: f32) -> Self {
        self + (other - self) * t
    }
}

impl Interpolate for Vec2 {
    fn interpolate(&self, other: &Self, t: f32) -> Self {
        Vec2::new(
            self.x.interpolate(&other.x, t),
            self.y.interpolate(&other.y, t),
        )
    }
}

impl Interpolate for Color {
    fn interpolate(&self, other: &Self, t: f32) -> Self {
        Color {
            r: self.r.interpolate(&other.r, t),
            g: self.g.interpolate(&other.g, t),
            b: self.b.interpolate(&other.b, t),
            a: self.a.interpolate(&other.a, t),
        }
    }
}

/// Easing functions for animations
pub enum Easing {
    /// Linear interpolation
    Linear,
    /// Quadratic ease in
    EaseInQuad,
    /// Quadratic ease out
    EaseOutQuad,
    /// Quadratic ease in and out
    EaseInOutQuad,
}

impl Easing {
    /// Apply the easing function to a progress value (0.0 to 1.0)
    // TODO: Make sure input is within valid range
    pub fn apply(&self, t: f32) -> f32 {
        match self {
            Easing::Linear => t,
            Easing::EaseInQuad => t * t,
            Easing::EaseOutQuad => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::EaseInOutQuad => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
        }
    }
}

/// Base animation structure that handles timing and progress
pub struct Animation {
    /// When the animation started
    start_time: Instant,
    /// Duration of the animation in seconds
    duration: f32,
    /// Easing function to use
    easing: Easing,
}

impl Animation {
    /// Create a new animation
    pub fn new(duration: f32, easing: Easing) -> Self {
        Self {
            start_time: Instant::now(),
            duration,
            easing,
        }
    }

    /// Get the raw progress (0.0 to 1.0, clamped) based on elapsed time
    pub fn raw_progress(&self) -> f32 {
        let elapsed = self.start_time.elapsed().as_secs_f32();
        (elapsed / self.duration).clamp(0.0, 1.0)
    }

    /// Get the eased progress (0.0 to 1.0) based on elapsed time and easing function
    pub fn progress(&self) -> f32 {
        self.easing.apply(self.raw_progress())
    }

    /// Check if the animation is complete
    pub fn is_complete(&self) -> bool {
        self.raw_progress() >= 1.0
    }
}

/// Trait for objects that can be drawn with animation
pub trait Drawable {
    /// Draw the object with the given progress value (0.0 to 1.0)
    fn draw(&self) -> AnimationStatus;
}

/// Text animation that fades over time
pub struct TextAnimation {
    /// Base animation properties
    animation: Animation,
    /// Text content
    text: String,
    /// Position on screen
    position: Vec2,
    /// Base color (alpha will be modified based on animation)
    color: Color,
    /// Font size
    font_size: u16,
    // Opacity (could really just be animating the color, but whatever)
    opacity: AnimatedValue<f32>,
    /// Optional custom font
    font: Option<Font>,
}

impl TextAnimation {
    /// Create a new text animation
    pub fn new(
        text: &str,
        position: Vec2,
        color: Color,
        font_size: u16,
        start_opacity: f32,
        end_opacity: f32,
        duration: f32,
        easing: Easing,
        font: Option<Font>,
    ) -> Self {
        Self {
            animation: Animation::new(duration, easing),
            text: text.to_string(),
            position,
            color,
            font_size,
            opacity: AnimatedValue {start: start_opacity, end: end_opacity},
            font,
        }
    }
}

impl Drawable for TextAnimation {
    fn draw(&self) -> AnimationStatus {
        // let opacity = self.start_opacity.interpolate(&self.end_opacity, self.animation.progress());
        let opacity = self.opacity.start.interpolate(&self.opacity.end, self.animation.progress());
        // let op2 = self.opacity.interpolate(self.animation.progress()); would be better,
        // but not worth implementing on the "back"end rn
        let mut draw_color = self.color;
        draw_color.a = opacity;

        draw_text_ex(
            &self.text,
            self.position.x,
            self.position.y,
            TextParams {
                font_size: self.font_size,
                color: draw_color,
                font: self.font.as_ref(),
                ..Default::default()
            },
        );

        if self.animation.is_complete() {
            AnimationStatus::Completed
        } else {
            AnimationStatus::Active
        }
    }
}

/// Animation manager that handles all active animations
pub struct AnimationManager {
    animations: VecDeque<Box<dyn Drawable>>,
}

impl AnimationManager {
    /// Create a new animation manager
    pub fn new() -> Self {
        Self {
            animations: VecDeque::new(),
        }
    }

    /// Add a new animation
    pub fn add<D: Drawable + 'static>(&mut self, drawable: D) {
        self.animations.push_back(Box::new(drawable));
    }

    /// Draw all animations and clean up completed ones
    pub fn draw(&mut self) {
        let count = self.animations.len();
        for _ in 0..count {
            if let Some(animation) = self.animations.pop_front() {
                match animation.draw() {
                    AnimationStatus::Active => self.animations.push_back(animation),
                    AnimationStatus::Completed => {} // Drop the animation
                }
            }
        }
    }

    /// Get the number of active animations
    pub fn count(&self) -> usize {
        self.animations.len()
    }
}

// Extension methods for common animation creation
impl AnimationManager {
    /// Add a text animation that fades out
    pub fn add_text_fade_out(
        &mut self,
        text: &str,
        position: Vec2,
        color: Color,
        font_size: u16,
        duration: f32,
        font: Option<Font>,
    ) {
        self.add(TextAnimation::new(
            text,
            position,
            color,
            font_size,
            1.0,
            0.0,
            duration,
            Easing::EaseOutQuad,font,
        ));
    }

    /// Add a text animation that fades in
    pub fn add_text_fade_in(
        &mut self,
        text: &str,
        position: Vec2,
        color: Color,
        font_size: u16,
        duration: f32,
        font: Option<Font>,
    ) {
        self.add(TextAnimation::new(
            text,
            position,
            color,
            font_size,
            0.0,
            1.0,
            duration,
            Easing::EaseInQuad,
            font,
        ));
    }
}
