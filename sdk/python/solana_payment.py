from solana.rpc.api import Client

class PaymentClient:
    def __init__(self, endpoint: str = \"https://api.mainnet-beta.solana.com\"):
        self.client = Client(endpoint)

    def get_balance(self, address: str) -> float:
        resp = self.client.get_balance(address)
        return resp.value / 1e9 if resp.value else 0.0
