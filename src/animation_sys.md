# Documentation of animation_sys.rs

## Overall Structure
The `Animation` struct (and its dependices, `Easing` and `Interpolate`) track the progress of the animation and provides the eased progress value.

`Drawable::draw()` does the heavy lifiting, taking the eased progress value and actually applying that to the object in question, and then calling the relavent macroquad draw function.

`AnimationManager` holds a queue of all active animations, and is the main API for the rest of the project.

## Creating an animation
To create an animation, first create the `_Animation` struct, for instance `TextAnimation`, which holds the information needed for drawing, an `animation: Animation` field, and `AnimatedValue<T>`'s for each value you would like to be able to animate.

Next, impl `Drawable` for your new struct, interfacing with the `AnimatedValue<T>` by doing ``let opacity = self.opacity.start.interpolate(&self.opacity.end, self.animation.progress());``

Finally (optinally), add a convinent constructor to the `impl AnimationManager` block at the end of the file.
