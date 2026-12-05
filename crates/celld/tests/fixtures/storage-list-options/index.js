import { DurableObject } from "cloudflare:workers";

// List options whose fields are getters on the prototype, as a class that
// wasm-bindgen generates for Rust passes them.
class ListOptions {
  get prefix() {
    return "wake/";
  }
}

export class Store extends DurableObject {
  async fetch() {
    await this.ctx.storage.put("history_id", "outside the prefix");
    await this.ctx.storage.put("wake/1", "inside the prefix");
    const asynchronous = [...(await this.ctx.storage.list(new ListOptions())).keys()];
    const synchronous = [...this.ctx.storage.kv.list(new ListOptions())].map(([key]) => key);
    const plain = [...(await this.ctx.storage.list({ startAfter: "history_id", limit: 1 })).keys()];
    return Response.json({ asynchronous, synchronous, plain });
  }
}

export default {
  fetch(request, env) {
    return env.STORE.getByName("store").fetch(request);
  },
};
