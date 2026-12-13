pub use opendocs_core::capture::Shot;
use opendocs_core::output::Response;
pub fn run(file: &str, out: Option<String>, slide: Option<String>, strict: bool) -> Response<Shot> {
    match super::load(file) {
        Ok((doc, _)) => opendocs_core::capture::run(&doc, out, slide, strict),
        Err(e) => Response::from(Err(e)),
    }
}
