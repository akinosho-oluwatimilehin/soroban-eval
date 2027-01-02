"""Model providers. Each one takes (model, prompt) and returns the reply text."""
import http.client, json, os, time, urllib.error, urllib.request

# A connection can fail before the request is sent, while waiting, or halfway through the reply.
NETWORK_ERRORS = (urllib.error.URLError, TimeoutError, ConnectionError, http.client.IncompleteRead)


class Reply(str):
    """The reply text, which can also carry the token counts the provider reported."""
    usage = None


def extract_gemini_usage(data: dict) -> "dict | None":
    meta = data.get("usageMetadata")
    if not isinstance(meta, dict):
        return None
    usage = {}
    if "promptTokenCount" in meta:
        usage["input_tokens"] = meta["promptTokenCount"]
    if "candidatesTokenCount" in meta:
        usage["output_tokens"] = meta["candidatesTokenCount"]
    if "totalTokenCount" in meta:
        usage["total_tokens"] = meta["totalTokenCount"]
    elif "input_tokens" in usage or "output_tokens" in usage:
        usage["total_tokens"] = usage.get("input_tokens", 0) + usage.get("output_tokens", 0)
    return usage or None


def gemini(model: str, prompt: str) -> str:
    key = os.environ.get("GEMINI_API_KEY")
    if not key:
        raise SystemExit("Set the GEMINI_API_KEY environment variable first.")
    request = urllib.request.Request(
        f"https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent",
        data=json.dumps({"contents": [{"parts": [{"text": prompt}]}]}).encode(),
        headers={"Content-Type": "application/json", "x-goog-api-key": key},
    )
    for attempt in range(4):
        try:
            with urllib.request.urlopen(request, timeout=300) as response:
                data = json.load(response)
            break
        except urllib.error.HTTPError as error:
            if error.code in (429, 500, 503) and attempt < 3:
                wait = 20 * (attempt + 1)  # free tier limits are per minute
                print(f"      Gemini returned {error.code}, retrying in {wait}s", flush=True)
                time.sleep(wait)
                continue
            raise SystemExit(f"Gemini error {error.code}: {error.read().decode()[:500]}")
        except NETWORK_ERRORS as error:
            if attempt < 3:
                wait = 20 * (attempt + 1)
                print(f"      No reply from Gemini ({error}), retrying in {wait}s", flush=True)
                time.sleep(wait)
                continue
            raise SystemExit(f"Could not get a reply from Gemini (network or timeout): {error}")
    try:
        parts = data["candidates"][0]["content"]["parts"]
    except (KeyError, IndexError):
        raise SystemExit(f"Gemini returned no answer: {json.dumps(data)[:500]}")
    text = "".join(p.get("text", "") for p in parts if not p.get("thought"))
    reply = Reply(text)
    reply.usage = extract_gemini_usage(data)
    return reply


PROVIDERS = {"gemini": gemini}
