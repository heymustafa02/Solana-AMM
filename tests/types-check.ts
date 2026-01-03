import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";
import { describe, it, before } from "mocha";
import BN from "bn.js";

describe("Type Check", () => {
  it("Can use imported types", () => {
    const num = new BN(123);
    expect(num.toString()).to.equal("123");
  });
}); 