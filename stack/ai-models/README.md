# ai-models

A client for AI models that a service hosts, called from a server. It speaks the "chat completions" API, which model servers such as vLLM and many hosted services share, and reads an answer whole or as it is written. Issue: [#1431](https://github.com/openrattleorg/rattle/issues/1431).

```rust
use ai_models::{Chat, Client, Message, Role, Stop};

let client = Client::new("http://127.0.0.1:8000/v1")?;
let mut chat = Chat::new("ibm-granite/granite-4.2-3b", vec![Message::new(Role::User, "What is a café?")]);
chat.max_tokens = Some(200);

let answer = client.chat(&chat)?;
if answer.stop == Stop::Length {
    // The text is not complete: the model reached its limit.
}

for piece in client.stream(&chat)? {
    print!("{}", piece?);
}
```

A hosted service needs a key and the roots to trust: `Client::new("https://api.example.com/v1")?.with_key(&key).with_options(options)`, where `options.tls` holds the roots ([`client`](../client/README.md) says how to load them). Read the key from the environment or a secret store.

## Tool calls

A model can ask the program to call a function, and go on with what it gave back:

```rust
use ai_models::{Chat, Client, Message, Role, Stop, Tool};

let client = Client::new("http://127.0.0.1:8000/v1")?;
let mut chat = Chat::new("ibm-granite/granite-4.2-3b", vec![Message::new(Role::User, "Do I need a coat in Oslo?")]);
chat.max_tokens = Some(1000);
let city = json::decode(r#"{"type": "object", "properties": {"city": {"type": "string"}}, "required": ["city"]}"#).expect("the schema is JSON");
chat.tools.push(Tool::new("weather", "The weather in a city, now", city));

for _ in 0..5 {
    let answer = client.chat(&chat)?;
    if answer.stop == Stop::Length {
        return Err("the model reached its limit, so its text or its calls are not complete".into());
    }
    if answer.calls.is_empty() {
        println!("{}", answer.text);
        break;
    }
    chat.messages.push(Message::with_calls(&answer.text, &answer.calls));
    for call in &answer.calls {
        let result = match (call.name.as_str(), call.decode()) {
            ("weather", Ok(arguments)) => weather(&arguments),
            (_, Err(error)) => error.to_string(),
            (name, _) => format!("there is no tool {name}"),
        };
        chat.messages.push(Message::result(call, &result));
    }
}
```

A stream gives its text in pieces and its calls at the end, in `Stream::calls`.

**Set `Chat::max_tokens` when you use tools.** A model that reaches its token limit inside a call leaves the call unfinished, and not every service says so. For a whole answer that was cut off at 8 tokens, vLLM gave the reason `tool_calls` and the call `weather` with the arguments `{}`, because it closes the JSON itself. Only the number of tokens shows it, so this crate compares that with the limit of the request and says `Stop::Length`. In a stream, ask for the number too: `stream_options` with `include_usage` in `Chat::extra`. One answer at a time: with tools, `n` in `Chat::extra` can only be 1, since the tokens of several answers are counted together. Without a limit in the request, an answer that filled the model's whole context can still pass for a finished one.

**A call is text that a model wrote.** Nothing is called by itself, and neither the name nor the arguments are checked against `Chat::tools`: do that before you act on one, as with input from a stranger, and set a limit to the rounds. A service may refuse a conversation that repeats arguments that are not JSON.

Which tool the model must use, or whether it may ask for several at once, goes in `Chat::extra` (`tool_choice`, `parallel_tool_calls`). Without a `tool_choice`, vLLM gives calls only when it was started with `--enable-auto-tool-choice` and the `--tool-call-parser` of the model.

## What has been tried

The tests read answers that were recorded from vLLM 0.27.1: a whole one, a streamed one, both cut by a token limit, and a refusal. The answers that ask to slow down are written by hand after the HTTP standard, since nothing here can overload a service. By hand, the first example ran against that server, and `https://api.openai.com/v1` was reached over TLS and refused a request without a key (401), which was read as `Error::Refused`. **No answer of a hosted service has been read yet.** Tool calls are recorded from vLLM 0.30.1rc1 with `nvidia/Qwen3.8-27B-NVFP4`, whole, streamed and cut by a token limit; the rest of their answers in the tests are written by hand. The loop above ran against that server too. `client` speaks TLS 1.3 only and offers ChaCha20-Poly1305 first and AES-128-GCM second, so a service that has only TLS 1.2 or only AES-256-GCM cannot be reached.

## The properties it keeps

| What it keeps | Why |
|---|---|
| An answer that was cut off is `Error::Cut`, whole or streamed; a stream gives the pieces that came before it | Half an answer is never taken for all of it |
| An answer that reached its token limit has `Stop::Length`; one with tool calls has it too when the count of its tokens shows it | The same, when the model and not the network stopped early |
| 429 and 503 are `Error::Busy`, with the seconds of `Retry-After` when there are any (a date there is not read); any other refusal is `Error::Refused` | Only the first is worth trying again |
| Tool calls are given only when the model was finished, in a stream only at its end. After any other reason to stop there are none, and none at the token limit when the request sets one and the service sends the count | The last call may be cut off, and others may be missing |
| `ToolCall::decode` refuses arguments that are not a whole JSON object, and an empty text too. It cannot see a cut that the service has closed | Without a count of the tokens, a `delete` whose arguments had not begun would look like one that needs none |
| Two calls are never put together into one. One without an ID or a name is `Error::Malformed`, and so are two with the same ID | The program would call what nobody asked for, or could not answer it |
| Nothing is sent again by itself | A second request costs money: the caller decides |
| `Options::timeout` (120 s) is for a whole answer; in a stream it is for the time until it starts and then for each wait, and `with_longest_stream` (10 min) is for all of it | A service that is silent, or that sends a byte now and then, cannot hold the caller |
| `Options::max_body` (10 MiB) is for all the bytes of an answer, streamed or not | A service cannot fill memory, or send for ever |
| A key goes over `http://` only to this machine, unless `allow_cleartext_key` is called | On a network, anyone on the way could read it |
| A key never appears in `Debug` output | Debug output ends up in logs |

## What it leaves out

- Only text and tool calls are sent and read. Images, a model's reasoning and its own refusals are not in `Answer`; when a model wrote only those, `text` is empty.
- A tool is a function with a JSON Schema. The kinds that a service adds, such as a search that it runs itself, are not known here.
- Only the first choice is read.
- `Chat::extra` sends fields that this crate does not know, such as `stream_options` (`{"include_usage": true}` asks for the token counts of a stream) or `max_completion_tokens`, which some services want in place of `max_tokens`.
- A service with an API of its own needs its own request and answer.

```sh
stack/test.sh ai-models
```
