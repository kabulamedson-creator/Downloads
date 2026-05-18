// The Origin Network v3.0 - Proof of Origin TypeScript Bindings
// Generated using napi-rs from the poo-core Rust library.

import { load } from '@napi-rs/core';

// Load the native binding. The binary name is determined by napi-rs based on the
// crate name and target platform. We use the `load` helper to find the correct
// binary in the module's directory.
const binding = load({
  // The name of the Rust crate (from Cargo.toml) is "poo-core"
  // napi-rs will generate a binary named `poo_core` for the target platform.
  // We'll try to load it from the current directory.
  // If that fails, we'll try to load it from the `build` directory.
  // The `load` function handles this automatically.
  name: 'poo_core',
  // The binding is asynchronous, so we return a promise.
  // We'll wrap the binding in a class to provide a clean API.
});

// Export the types and classes from the binding.
// We'll define the TypeScript interfaces that match the NAPI exported structs.

export class SoftwareSigner {
  private _binding: any;

  constructor() {
    this._binding = new binding.SoftwareSignerClass();
  }

  static fromBytes(key: Buffer): SoftwareSigner {
    const instance = new SoftwareSigner();
    instance._binding = binding.SoftwareSignerClass.fromBytes(key);
    return instance;
  }

  toBytes(): Buffer {
    return this._binding.toBytes();
  }

  verifyingKeyBytes(): Buffer {
    return this._binding.verifyingKeyBytes();
  }

  // async signPrehashed(digest: Buffer): Promise<Buffer> {
  //   return this._binding.signPrehashed(digest);
  // }
}

export class OriginPoo {
  private _binding: any;

  constructor(data: Buffer | string, signer: SoftwareSigner) {
    // The binding constructor expects Either3<Vec<u8>, String, Uint8Array>
    // We'll convert the data to a Buffer and let the binding handle it.
    // The binding's constructor is async, so we need to handle that.
    // However, the napi-rs generated constructor is asynchronous.
    // We'll need to use async/await in an async context.
    // For simplicity, we'll make the constructor synchronous by using the
    // binding's synchronous constructor if available, or we'll wrap in a promise.
    // We'll change the approach: we'll provide a static factory method.
    throw new Error("Use OriginPoo.create() instead of constructor");
  }

  static async create(
    data: Buffer | string,
    signer: SoftwareSigner
  ): Promise<OriginPoo> {
    const instance = new OriginPoo();
    // The binding's new method is asynchronous.
    instance._binding = await binding.OriginPooClass.new(data, signer._binding);
    return instance;
  }

  async verify(data: Buffer | string): Promise<boolean> {
    return this._binding.verify(data);
  }

  serialize(): Buffer {
    return this._binding.serialize();
  }

  static deserialize(bytes: Buffer): OriginPoo {
    const instance = new OriginPoo();
    instance._binding = binding.OriginPooClass.deserialize(bytes);
    return instance;
  }

  hash(): Buffer {
    return this._binding.hash();
  }

  signature(): Buffer {
    return this._binding.signature();
  }

  verifyingKey(): Buffer {
    return this._binding.verifyingKey();
  }
}

// Export helper functions
export function generateRandomBytes(length: number): Buffer {
  return binding.generateRandomBytes(length);
}

// Export the binding object for advanced usage.
export default binding;