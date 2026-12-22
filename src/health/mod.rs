pub(crate) mod boundary {
    mod health_check;

    pub(crate) use health_check::{db_probe, http_probe};
}
