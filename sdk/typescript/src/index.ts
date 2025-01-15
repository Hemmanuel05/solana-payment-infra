import { Connection, PublicKey } from \"@solana/web3.js\";

export class PaymentClient {
  constructor(private connection: Connection) {}

  async getBalance(address: string): Promise<number> {
    const pubkey = new PublicKey(address);
    const balance = await this.connection.getBalance(pubkey);
    return balance / 1e9;
  }
}
