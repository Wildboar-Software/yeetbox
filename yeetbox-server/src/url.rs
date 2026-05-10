use crate::grpc::remotefs::{GetPresignedUrlArg};
use crate::utils::grpc_timestamp_to_chrono;

pub fn get_presigned_url (
    arg: &GetPresignedUrlArg,
    url_id: u64,
    service_id: Option<&str>,
) -> Result<String, ()> {
    let mut params: Vec<String> = Vec::with_capacity(16);
    params.push("v=1".into());
    params.push(format!("id={}", url_id));
    if let Some(sid) = service_id {
        params.push(format!("sid={}", sid));
    }
    // TODO: Signing key ID (kid)
    // TODO: Signing algorithm (alg)
    if let Some(timeband) = &arg.timeband {
        if let Some(start_time) = &timeband.start_time {
            if let Some(t) = grpc_timestamp_to_chrono(&start_time) {
                let ts = t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
                params.push(format!("ts={}", ts));
            }
        }
        if let Some(end_time) = &timeband.end_time {
            if let Some(t) = grpc_timestamp_to_chrono(&end_time) {
                let te = t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
                params.push(format!("te={}", te));
            }
        }
    }
    Ok(params.join("&")) // FIXME: Sign
}
