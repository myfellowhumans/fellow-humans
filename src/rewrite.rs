use crate::composer::compose_prompt;
use crate::params::ResolvedConfig;
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::json;
use std::fs;
use std::path::Path;
use std::time::Duration;

pub const OPENAI_DEFAULT_REWRITE_MODEL: &str = "gpt-5.4";
const RESPONSES_API_URL: &str = "https://api.openai.com/v1/responses";

#[derive(Debug, Deserialize)]
struct ResponsesApiResponse {
    output: Vec<ResponseOutputItem>,
}

#[derive(Debug, Deserialize)]
struct ResponseOutputItem {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    content: Vec<ResponseContentItem>,
}

#[derive(Debug, Deserialize)]
struct ResponseContentItem {
    #[serde(rename = "type")]
    kind: String,
    text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ResponsesApiErrorEnvelope {
    error: ResponsesApiError,
}

#[derive(Debug, Deserialize)]
struct ResponsesApiError {
    message: String,
}

pub fn rewrite_file_with_openai(
    api_key: &str,
    model: &str,
    resolved: &ResolvedConfig,
    path: &Path,
    instruction: Option<&str>,
) -> Result<String, String> {
    let source_text = fs::read_to_string(path)
        .map_err(|e| format!("Error reading rewrite input file {}: {e}", path.display()))?;

    rewrite_text_with_openai(
        api_key,
        model,
        resolved,
        &source_text,
        Some(&path.display().to_string()),
        instruction,
    )
}

pub fn rewrite_text_with_openai(
    api_key: &str,
    model: &str,
    resolved: &ResolvedConfig,
    source_text: &str,
    source_path: Option<&str>,
    instruction: Option<&str>,
) -> Result<String, String> {
    if api_key.trim().is_empty() {
        return Err("OpenAI API key is empty.".to_string());
    }

    let instructions = compose_prompt(resolved)?;
    let user_prompt = build_rewrite_user_prompt(source_text, source_path, instruction);
    let request_body = json!({
        "model": model,
        "store": false,
        "reasoning": {
            "effort": "low"
        },
        "instructions": instructions,
        "text": {
            "format": {
                "type": "text"
            }
        },
        "input": [
            {
                "role": "user",
                "content": [
                    {
                        "type": "input_text",
                        "text": user_prompt
                    }
                ]
            }
        ]
    });

    let client = Client::builder()
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| format!("Error creating HTTP client: {e}"))?;

    let response = client
        .post(RESPONSES_API_URL)
        .bearer_auth(api_key)
        .json(&request_body)
        .send()
        .map_err(|e| format!("Error calling OpenAI Responses API: {e}"))?;

    let status = response.status();
    let response_text = response
        .text()
        .map_err(|e| format!("Error reading OpenAI Responses API body: {e}"))?;

    if !status.is_success() {
        if let Ok(error_body) = serde_json::from_str::<ResponsesApiErrorEnvelope>(&response_text) {
            return Err(format!(
                "OpenAI Responses API error ({}): {}",
                status.as_u16(),
                error_body.error.message
            ));
        }

        return Err(format!(
            "OpenAI Responses API error ({}): {}",
            status.as_u16(),
            response_text
        ));
    }

    let parsed = serde_json::from_str::<ResponsesApiResponse>(&response_text)
        .map_err(|e| format!("Error parsing OpenAI Responses API response: {e}"))?;

    extract_output_text(&parsed)
}

fn build_rewrite_user_prompt(
    source_text: &str,
    source_path: Option<&str>,
    instruction: Option<&str>,
) -> String {
    let mut prompt = String::new();
    prompt.push_str("Rewrite the following file contents.\n\n");
    prompt.push_str("Requirements:\n");
    prompt.push_str("- Return only the full rewritten file contents.\n");
    prompt.push_str("- Do not add code fences, commentary, or preamble.\n");
    prompt.push_str(
        "- Preserve the original language, file format, structure, and meaning unless the explicit rewrite instruction says otherwise.\n",
    );
    prompt.push_str("- Keep technical correctness intact.\n");

    if let Some(path) = source_path {
        prompt.push_str("\nFile path:\n");
        prompt.push_str(path);
        prompt.push('\n');
    }

    if let Some(instruction) = instruction {
        prompt.push_str("\nAdditional rewrite instruction:\n");
        prompt.push_str(instruction);
        prompt.push('\n');
    }

    prompt.push_str("\nOriginal file contents:\n<<<BEGIN_FILE\n");
    prompt.push_str(source_text);
    prompt.push_str("\nEND_FILE");
    prompt
}

fn extract_output_text(response: &ResponsesApiResponse) -> Result<String, String> {
    let mut parts = Vec::new();

    for item in &response.output {
        if item.kind != "message" {
            continue;
        }

        for content in &item.content {
            if content.kind == "output_text"
                && let Some(text) = &content.text
            {
                parts.push(text.clone());
            }
        }
    }

    if parts.is_empty() {
        return Err("OpenAI Responses API response did not include text output.".to_string());
    }

    Ok(parts.join(""))
}

#[cfg(test)]
mod tests {
    use super::{ResponsesApiResponse, build_rewrite_user_prompt, extract_output_text};

    #[test]
    fn rewrite_prompt_includes_path_and_instruction() {
        let prompt = build_rewrite_user_prompt(
            "Hello world",
            Some("docs/post.md"),
            Some("Tighten the prose."),
        );

        assert!(prompt.contains("docs/post.md"));
        assert!(prompt.contains("Tighten the prose."));
        assert!(prompt.contains("Hello world"));
        assert!(prompt.contains("Return only the full rewritten file contents."));
    }

    #[test]
    fn extract_output_text_reads_message_text_parts() {
        let response: ResponsesApiResponse = serde_json::from_str(
            r#"{
              "output": [
                {
                  "type": "message",
                  "content": [
                    {
                      "type": "output_text",
                      "text": "Rewritten file body."
                    }
                  ]
                }
              ]
            }"#,
        )
        .unwrap();

        let output = extract_output_text(&response).unwrap();
        assert_eq!(output, "Rewritten file body.");
    }

    #[test]
    fn extract_output_text_rejects_missing_text() {
        let response: ResponsesApiResponse = serde_json::from_str(
            r#"{
              "output": [
                {
                  "type": "function_call",
                  "content": []
                }
              ]
            }"#,
        )
        .unwrap();

        let result = extract_output_text(&response);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("did not include text output"));
    }
}
