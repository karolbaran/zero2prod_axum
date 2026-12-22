pub mod boundary {
    mod subscriptions_resource;
    pub use subscriptions_resource::FormData;
    pub(crate) use subscriptions_resource::{subscribe, subscriptions, subscriptions_form_data};
}

pub mod entity {
    mod subscription;
    pub use subscription::Subscription;
}
