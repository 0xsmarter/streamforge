pub fn validate_ip(input: &str) -> bool {
    input.parse::<std::net::IpAddr>().is_ok()
}

pub fn validate_url(input: &str) -> bool {
    url::Url::parse(input).is_ok()
}

pub fn validate_port(input: &str) -> bool {
    input.parse::<u16>().is_ok()
}
