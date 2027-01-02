"""Model providers. Each one takes (model, prompt) and returns the reply text."""
import http.client, json, os, time, urllib.error, urllib.request

# A connection can fail before the request is sent, while waiting, or halfway through the reply.
NETWORK_ERRORS = (urllib.error.URLError, TimeoutError, ConnectionError, http.client.IncompleteRead)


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
    return "".join(p.get("text", "") for p in parts if not p.get("thought"))


PROVIDERS = {"gemini": gemini}
