# flash-client (Python SDK)

Zero-config Python client and 1-line drop-in adapters for the **Flash Causal Proof Engine** (`#832`).

## Install
```bash
pip install flash-client
```

## Quickstart
```python
from flash_client import FlashClient
from flash_client.adapters.langchain import FlashStore
from flash_client.adapters.crewai import FlashMemory
from flash_client.adapters.llamaindex import FlashRetriever
from flash_client.adapters.autogen import FlashCausalMemory

client = FlashClient()
receipt = client.remember("Auth tokens expire in 15m", node_type="decision", tags=["auth"])
found = client.recall(handle="auth")
```
