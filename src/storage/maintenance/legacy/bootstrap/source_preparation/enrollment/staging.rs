mod api;
mod birth;
mod publication;
mod run;

struct Request {
    mode: u8,
    generation: u64,
}
