//! Component-scoped replacement for the upstream press-and-hold timer.

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use dioxus_core::Task;

#[derive(Clone)]
pub struct UsePressHold {
    pub progress_signal: Signal<f64>,
    pub is_holding_signal: Signal<bool>,
    #[cfg(target_arch = "wasm32")]
    animation: Signal<Option<Task>>,
    #[cfg(target_arch = "wasm32")]
    duration_ms: u32,
    #[cfg(target_arch = "wasm32")]
    on_complete: Callback<()>,
    disabled: bool,
}

impl UsePressHold {
    pub fn on_pointer_down(&self) {
        if self.disabled || *self.is_holding_signal.peek() {
            return;
        }
        let mut holding = self.is_holding_signal;
        holding.set(true);
        #[cfg(target_arch = "wasm32")]
        self.animate(true);
    }

    pub fn on_pointer_up(&self) {
        if !*self.is_holding_signal.peek() {
            return;
        }
        let mut holding = self.is_holding_signal;
        holding.set(false);
        #[cfg(target_arch = "wasm32")]
        self.animate(false);
    }

    #[cfg(target_arch = "wasm32")]
    fn animate(&self, forward: bool) {
        use gloo_timers::future::TimeoutFuture;

        let mut animation = self.animation;
        if let Some(task) = animation.take() {
            task.cancel();
        }

        let mut progress = self.progress_signal;
        let mut holding = self.is_holding_signal;
        let initial = *progress.peek();
        if !forward && initial <= 0.0 {
            return;
        }
        let duration = f64::from(self.duration_ms.max(1));
        let on_complete = self.on_complete;
        let start = js_sys::Date::now();
        // Dioxus drops this task when the owning component unmounts. The
        // pending timeout is then dropped with it, before it can touch a signal.
        animation.set(Some(spawn(async move {
            loop {
                TimeoutFuture::new(16).await;
                let delta = (js_sys::Date::now() - start) / duration;
                let value = if forward {
                    initial + delta
                } else {
                    initial - delta
                };
                if (forward && value >= 1.0) || (!forward && value <= 0.0) {
                    animation.set(None);
                    holding.set(false);
                    progress.set(0.0);
                    if forward {
                        on_complete.call(());
                    }
                    return;
                }
                progress.set(value);
            }
        })));
    }
}

#[must_use]
pub fn use_press_hold(duration_ms: u32, on_complete: Callback<()>, disabled: bool) -> UsePressHold {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (duration_ms, on_complete);
    UsePressHold {
        progress_signal: use_signal(|| 0.0),
        is_holding_signal: use_signal(|| false),
        #[cfg(target_arch = "wasm32")]
        animation: use_signal(|| None),
        #[cfg(target_arch = "wasm32")]
        duration_ms,
        #[cfg(target_arch = "wasm32")]
        on_complete,
        disabled,
    }
}
