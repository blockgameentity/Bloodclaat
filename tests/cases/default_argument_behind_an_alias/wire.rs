// A generic struct whose parameter has a default, and an alias that leaves it out, as aws-smithy-runtime-api's
// Response<B = SdkBody> and HttpResponse.
#[derive(Debug, Clone)]
pub struct Body(pub Vec<u8>);

#[derive(Debug, Clone)]
pub struct Response<B = Body> {
    pub status: u16,
    pub body: B,
}

pub type HttpResponse = Response;

impl<B> Response<B> {
    pub fn new(status: u16, body: B) -> Self {
        Response { status, body }
    }
}

#[derive(Debug)]
pub struct Kept {
    pub last: Option<HttpResponse>,
}
