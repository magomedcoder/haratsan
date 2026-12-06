pub fn normalized_openai_endpoint(endpoint: &str) -> String {
    let base = endpoint.trim().trim_end_matches('/');
    if base.ends_with("/v1") {
        base.to_string()
    } else if base.ends_with("/embeddings") {
        base.trim_end_matches("/embeddings").to_string()
    } else {
        base.to_string()
    }
}

pub fn embeddings_url(base: &str) -> String {
    format!("{}/embeddings", normalized_openai_endpoint(base))
}

pub fn embeddings_url_v1(base: &str) -> String {
    format!("{}/v1/embeddings", normalized_openai_endpoint(base))
}
