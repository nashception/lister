use crate::ui::messages::app_message::AppMessage;
use iced_toaster::{Toast, ToastId};

#[derive(Clone, Debug)]
pub enum ToasterMessage {
    PushToast(Toast<AppMessage>),
    DismissToast(ToastId),
    HoverToast(ToastId, bool),
    Tick,
}
