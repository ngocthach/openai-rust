//! Image generation types, mirroring
//! `openai-python/src/openai/types/images_response.py` and
//! `image_generate_params.py`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::common::null_as_default;

/// Request body for `POST /images/generations`.
#[derive(Debug, Clone, Serialize)]
pub struct ImageGenerationRequest {
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    /// e.g. `"1024x1024"`, `"1792x1024"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    /// e.g. `"standard"`, `"hd"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    /// `"url"` (default) or `"b64_json"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_format: Option<String>,
    /// e.g. `"vivid"`, `"natural"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// `"png"`, `"webp"`, `"jpeg"`, `"gif"` or `"svg"` (GPT Image models).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,
    /// Additional request parameters flattened into the JSON body
    /// (`background`, `moderation`, `complexity`, `svg`, ...).
    #[serde(flatten, skip_serializing_if = "HashMap::is_empty")]
    pub extra: HashMap<String, serde_json::Value>,
}

impl ImageGenerationRequest {
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            model: None,
            n: None,
            size: None,
            quality: None,
            response_format: None,
            style: None,
            user: None,
            output_format: None,
            extra: HashMap::new(),
        }
    }

    /// `"png"`, `"webp"`, `"jpeg"`, `"gif"` or `"svg"`.
    pub fn output_format(mut self, format: impl Into<String>) -> Self {
        self.output_format = Some(format.into());
        self
    }

    /// Set an arbitrary extra parameter on the request body.
    pub fn param(mut self, key: impl Into<String>, value: impl Into<serde_json::Value>) -> Self {
        self.extra.insert(key.into(), value.into());
        self
    }

    pub fn model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    pub fn n(mut self, n: u32) -> Self {
        self.n = Some(n);
        self
    }

    pub fn size(mut self, size: impl Into<String>) -> Self {
        self.size = Some(size.into());
        self
    }

    pub fn quality(mut self, quality: impl Into<String>) -> Self {
        self.quality = Some(quality.into());
        self
    }

    pub fn response_format(mut self, response_format: impl Into<String>) -> Self {
        self.response_format = Some(response_format.into());
        self
    }

    /// Image style: `"vivid"` or `"natural"` (dall-e-3 only).
    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.style = Some(style.into());
        self
    }

    pub fn user(mut self, user: impl Into<String>) -> Self {
        self.user = Some(user.into());
        self
    }
}

/// One generated image.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImageData {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub b64_json: Option<String>,
    #[serde(default)]
    pub revised_prompt: Option<String>,
}

/// Response from `POST /images/generations`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ImagesResponse {
    #[serde(default)]
    pub created: Option<i64>,
    /// Missing or `null` reads as an empty list.
    #[serde(default, deserialize_with = "null_as_default")]
    pub data: Vec<ImageData>,
    /// The image model used; some names resolve to a dated version
    /// (`gpt-image-2` returns `gpt-image-2-2026-04-21`).
    #[serde(default)]
    pub model: Option<String>,
    /// `"png"`, `"webp"`, `"jpeg"`, `"gif"` or `"svg"`.
    #[serde(default)]
    pub output_format: Option<String>,
    /// Fields not modelled above (`usage`, `svg_usage`, `background`,
    /// `quality`, `size`, ...), kept readable and re-serializable.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn images_response_keeps_model_format_and_unmodelled_fields() {
        let json = serde_json::json!({
            "created": 1,
            "data": [{"b64_json": "PHN2Zy8+"}],
            "model": "gpt-image-2-2026-04-21",
            "output_format": "svg",
            "svg_usage": {"input_tokens": 1, "model": "m", "output_tokens": 2,
                          "reasoning_tokens": 0, "total_tokens": 3}
        });
        let resp: ImagesResponse = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(resp.model.as_deref(), Some("gpt-image-2-2026-04-21"));
        assert_eq!(resp.output_format.as_deref(), Some("svg"));
        assert_eq!(resp.extra["svg_usage"]["total_tokens"], 3);
        assert_eq!(
            serde_json::to_value(&resp).unwrap()["svg_usage"],
            json["svg_usage"]
        );
    }

    #[test]
    fn image_request_sends_output_format_and_extra_params() {
        let req = ImageGenerationRequest::new("a cat")
            .output_format("gif")
            .param("complexity", "low");
        let body = serde_json::to_value(&req).unwrap();
        assert_eq!(body["output_format"], "gif");
        assert_eq!(body["complexity"], "low");
        assert!(body.get("svg").is_none());
    }

    #[test]
    fn images_response_data_tolerates_null_and_missing() {
        let null: ImagesResponse = serde_json::from_str(r#"{"created": 1, "data": null}"#).unwrap();
        assert!(null.data.is_empty());
        let missing: ImagesResponse = serde_json::from_str(r#"{"created": 1}"#).unwrap();
        assert!(missing.data.is_empty());
        let present: ImagesResponse =
            serde_json::from_str(r#"{"data": [{"url": "https://x/y.png"}]}"#).unwrap();
        assert_eq!(present.data.len(), 1);
    }
}
