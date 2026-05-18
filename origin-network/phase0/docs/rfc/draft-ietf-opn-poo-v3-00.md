# Proof of Origin v3.0 (PoO v3.0) - Cryptographic Provenance Attestation
## Draft Specification
**draft-ietf-opn-poo-v3-00**
Note: This is a work-in-progress draft. Do not use for implementation.

## Status of This Memo

This Internet-Draft is submitted in full conformance with the provisions of BCP 78 and BCP 79.

Internet-Drafts are working documents of the Internet Engineering Task Force (IETF), its areas, and its working groups. Note that other groups may also distribute working documents as Internet-Drafts. The list of current Internet-Drafts is at https://datatracker.ietf.org/drafts/current/.

Internet-Drafts are draft documents valid for a maximum of six months and may be updated, replaced, or obsoleted by other documents at any time. It is inappropriate to use Internet-Drafts as reference material or to cite them other than as "work in progress."

This Internet-Draft will expire on [DATE SIX MONTHS FROM PUBLICATION].

## Copyright Notice

Copyright (c) 2026 The Origin Network. This document is subject to BCP 78 and the IETF Trust's Legal Provisions Relating to IETF Documents (https://trustee.ietf.org/license-info) in effect on the date of publication of this document. Please review these documents carefully, as they describe your rights and restrictions with respect to this document.

## Abstract

The Proof of Origin (PoO) v3.0 specification defines a ≤256-byte cryptographic provenance attestation mechanism for digital assets, including AI-generated media, software binaries, and creative works. PoO v3.0 utilizes a multi-modal hash pipeline combining SHA-256, perceptual hashing (pHash), and semantic embeddings (CLIP-512) to create a robust fingerprint of the attested data. This fingerprint is then signed using a hardware-bound private key (or software fallback) to produce a tamper-evident attestation. The specification includes mechanisms for derivative works, verification, and integration with existing metadata standards (EXIF, XMP, IPTC). PoO v3.0 is designed to be cryptographically agile, privacy-preserving, and amenable to decentralized verification ecosystems.

## Table of Contents

1. [Introduction](#1-introduction)
2. [Terminology](#2-terminology)
3. [PoO Payload Format](#3-poo-payload-format)
4. [Multi-Modal Hashing Pipeline](#4-multi-modal-hashing-pipeline)
5. [Hardware-Bound Signing](#5-hardware-bound-signing)
6. [Derivative Works and Provenance Chains](#6-derivative-works-and-provenance-chains)
7. [Verification Process](#7-verification-process)
8. [Metadata Embedding Strategies](#8-metadata-embedding-strategies)
9. [Security Considerations](#9-security-considerations)
10. [Privacy Considerations](#10-privacy-considerations)
11. [IANA Considerations](#11-iana-considerations)
12. [References](#12-references)
13. [Acknowledgments](#13-acknowledgments)

## 1. Introduction

The proliferation of AI-generated content and digital media has created an urgent need for reliable provenance mechanisms. Existing solutions often rely on centralized authorities, are easily stripped or forged, or fail to capture the nuanced lineage of derivative works. The Proof of Origin (PoO) v3.0 specification addresses these challenges by providing a compact, cryptographically secure attestation that can be embedded within or alongside digital assets.

PoO v3.0 builds upon lessons learned from earlier versions and incorporates advances in cryptographic hashing, machine learning embeddings, and hardware-based security. The specification is designed to be extensible, allowing for future updates to hash algorithms and signature schemes without breaking existing attestations.

### 1.1. Requirements Language

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT", "RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be interpreted as described in BCP 14 [RFC2119] [RFC8174] when, and only when, they appear in all capitals, as shown here.

## 2. Terminology

- **Attestation**: The PoO v3.0 structure containing the multi-modal hash and signature.
- **Multi-Modal Hash (MMH)**: The 32-byte output of the PoO v3.0 hashing pipeline.
- **Perceptual Hash (pHash)**: A hash designed to be robust to minor transformations (e.g., resizing, compression) of media content.
- **Semantic Embedding (CLIP-512)**: A 512-dimensional vector representing the semantic content of media, derived from a CLIP model, subsequently hashed to 32 bytes.
- **Hardware-Bound Signer**: A signing key that is physically or logically bound to a specific hardware module (e.g., TEE, Secure Enclave, HSM) and cannot be exported.
- **Derivative Work**: A new digital asset that incorporates or is based on one or more existing assets.
- **Provenance Chain**: A sequence of PoO attestations that document the lineage of a digital asset from its origin to its current state.
- **Verification**: The process of validating that a PoO attestation corresponds to a given piece of data.

## 3. PoO Payload Format

The PoO v3.0 attestation is a fixed-size binary structure designed for efficient storage and transmission. The total size is 128 bytes, well within the ≤256-byte requirement.

### 3.1. Binary Layout

| Field | Size (Bytes) | Description |
|-------|--------------|-------------|
| Version | 1 | Reserved for future use; MUST be 0x00 for v3.0 |
| Flags | 1 | Bitmask indicating attributes (see Section 3.2) |
| Multimodal Hash | 32 | The output of the multi-modal hashing pipeline |
| Signature | 64 | The Ed25519ph signature over the multimodal hash |
| Verification Key | 32 | The public key corresponding to the signer |
| Reserved | 32 | Padding to reach 128 bytes; MUST be zero |

### 3.2. Flags Field

The flags field is a single byte with the following bit assignments:

- Bit 0 (LSB): Hardware-bound key used (1) vs. software key (0)
- Bit 1: Reserved for future use (MUST be 0)
- Bit 2: Indicates presence of extension block (MUST be 0 for v3.0)
- Bits 3-7: Reserved (MUST be 0)

### 3.3. Example

An example PoO v3.0 attestation in hexadecimal format (truncated for brevity):

```
00 01  a1b2c3d4e5f678901234567890abcdef1234567890abcdef1234567890abcdef
 9876543210fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876
 543210fedcba9876543210fedcba9876543210fedcba9876543210fedcba98765432
 10fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210fe
 dcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210fedcba
 9876543210fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876
 543210fedcba9876543210fedcba9876543210fedcba9876543210fedcba98765432
 10fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210fe
 0000000000000000000000000000000000000000000000000000000000000000
```

*Note: The above is illustrative; actual values will vary.*

## 4. Multi-Modal Hashing Pipeline

The multi-modal hash (MMH) is designed to capture both the literal and semantic essence of the digital asset while providing resistance to common transformations and forgery attempts.

### 4.1. Pipeline Steps

1. **Content Preparation**: The input data is processed to extract relevant features for each hash component. For media files, this may involve decoding to a canonical format (e.g., raw PCM for audio, RGB raster for images).
2. **Component Hashing**:
   - **SHA-256**: Computed over the prepared content bytes.
   - **pHash**: A perceptual hash algorithm (e.g., pHash for images, audio waveform hashing) applied to the content, producing a hash digest.
   - **CLIP-512**: A CLIP model processes the content to generate a 512-dimensional embedding, which is then hashed to 32 bytes using SHA-256.
3. **Concatenation**: The three 32-byte hashes are concatenated in the order: SHA-256 || pHash || CLIP-512, producing a 96-byte intermediate value.
4. **Final Hash**: The 96-byte intermediate value is hashed using SHA-256 to produce the final 32-byte multimodal hash.

### 4.2. Mathematical Definition

Let:
- \( C \) be the prepared content bytes
- \( H_{256}(x) \) denote the SHA-256 hash of \( x \)
- \( P(x) \) denote the perceptual hash of \( x \) (outputting 32 bytes)
- \( L(x) \) denote the CLIP-512 embedding of \( x \), hashed to 32 bytes via SHA-256

Then:
\[
MMH(C) = H_{256}( H_{256}(C) || P(C) || L(C) )
\]

### 4.3. Design Rationale

- **SHA-256**: Provides strong cryptographic guarantees for detecting exact changes.
- **pHash**: Ensures that minor, non-semantic alterations (e.g., compression, resizing) do not drastically change the attestation, enabling robust matching for similar content.
- **CLIP-512**: Captures the semantic meaning of the content, allowing the attestation to reflect what the content "is about" rather than just its exact bit pattern.
- **Final SHA-256**: Combines the three components in a way that preserves the strengths of each while producing a uniformly distributed output.

### 4.4. Placeholder Notes

In this v3.0 draft, pHash and CLIP-512 are represented by placeholder functions that return fixed values. Implementations MUST replace these with actual perceptual hash and CLIP-512 processing pipelines before deployment in production environments.

## 5. Hardware-Bound Signing

To ensure the attestation cannot be forged without access to the signer's hardware, PoO v3.0 requires the use of a hardware-bound private key for signing the multimodal hash.

### 5.1. Signing Process

1. The multimodal hash (32 bytes) is presented to the hardware-bound signer.
2. The signer uses its embedded private key to create an Ed25519ph signature over the hash.
   - Ed25519ph is defined as: \( \text{Sig} = \text{Sign}_{SK}(H(M)) \), where \( H \) is the hash function (here, the multimodal hash is already computed).
3. The resulting 64-byte signature is attached to the attestation.
4. The corresponding public key (32 bytes) is included in the attestation for verification.

### 5.2. Hardware Binding Requirements

A hardware-bound signer MUST satisfy the following properties:
- The private key cannot be extracted from the hardware module under any feasible attack.
- Signing operations require explicit user or system consent (where applicable).
- The hardware module provides attestation of its authenticity (e.g., via Intel SGX quotes, Apple Secure Enclave attestation, or TPM certificates).

### 5.3. Software Fallback

For development and environments without suitable hardware, a software implementation of the signer is provided. However, deployments using the software signer MUST be clearly marked as such (via the flags field) and are NOT considered secure against key extraction attacks.

### 5.4. Cryptographic Agility

The signature algorithm is abstracted to allow future updates. While Ed25519 is used in v3.0, the specification anticipates migration to post-quantum signature algorithms (e.g., CRYSTALS-Dilithium) as they become standardized and available in hardware modules.

## 6. Derivative Works and Provenance Chains

PoO v3.0 supports the creation of derivative works while maintaining a verifiable lineage of provenance.

### 6.1. Derivative Attestation Process

To create a PoO for a derivative work:
1. Obtain the PoO attestation(s) of the parent work(s).
2. Verify the parent PoO(s) against the parent content (if available).
3. Compute the multimodal hash of the new content (the derivative work alone).
4. Combine the parent multimodal hash(es) with the new content's multimodal hash using a defined combining function (see Section 6.2).
5. Sign the combined hash using the hardware-bound signer to produce the derivative PoO.

### 6.2. Combining Function

The combining function for parent and child hashes is defined as:
\[
H_{combined} = H_{256}( H_{parent} || H_{new} )
\]
where \( H_{parent} \) is the multimodal hash of the parent work (or a combination of multiple parent hashes) and \( H_{new} \) is the multimodal hash of the new content.

For multiple parents, the parent hashes are concatenated in a deterministic order (e.g., lexicographical by hash value) before combining with the new hash.

### 6.3. Provenance Chain Validation

To validate a provenance chain:
1. Starting from the root origin, verify each PoO in the chain against its respective content.
2. Ensure that the combining function was correctly applied at each step.
3. Confirm that each signature is valid and generated by an authorized hardware-bound signer (where required).
4. Check that the sequence of attestations forms a continuous chain from origin to the current work.

### 6.4. Example

Consider an AI model (Parent A) used to generate an image (Child B), which is then edited by a user to create a final work (Child C):
- PoO_A attests to the AI model weights.
- PoO_B attests to the image, combining PoO_A's hash with the hash of the image generation process.
- PoO_C attests to the edited image, combining PoO_B's hash with the hash of the user's edits.

The resulting chain allows verification that the final work incorporates the AI model and the specific user edits.

## 7. Verification Process

Verification confirms that a PoO attestation is valid for a given piece of data.

### 7.1. Steps

1. Extract the multimodal hash, signature, and public key from the PoO attestation.
2. Compute the multimodal hash of the provided data using the same pipeline as used during attestation.
3. Compare the computed hash with the hash stored in the attestation. If they do not match exactly, the attestation is invalid.
4. Verify the signature over the stored hash using the provided public key. If the signature is invalid, the attestation is invalid.
5. (Optional) Check the flags field to determine if a hardware-bound signer was used and enforce policy accordingly.
6. (Optional) Validate any embedded metadata or extension blocks.

### 7.2. Pseudocode

```
function verify_poo(poo: PooAttestation, data: Bytes) -> bool:
    computed_mmh = compute_multimodal_hash(data)
    if computed_mmh != poo.multimodal_hash:
        return false
    return ed25519_verify(
        poo.public_key,
        poo.multimodal_hash,
        poo.signature
    )
```

### 7.3. Handling Placeholders

Implementations using the placeholder pHash and CLIP-512 functions MUST be clearly marked as non-production and SHOULD NOT be used in security-critical contexts.

## 8. Metadata Embedding Strategies

PoO v3.0 attestations are designed to be flexible in how they are associated with digital assets. They MAY be embedded within the asset's metadata, stored in a sidecar file, or recorded in a blockchain or distributed ledger.

### 8.1. Embedding in Common Metadata Formats

#### 8.1.1. EXIF and XMP (for images, video, audio)
- The PoO attestation can be stored as a binary blob in a custom EXIF tag (e.g., 0xXXYY) or as a base64-encoded string in an XMP property (e.g., `origin:poo`).
- Implementations SHOULD use the URI `http://origin-network.org/poo/v3.0` as the namespace identifier.

#### 8.1.2. ID3 (for audio files)
- The PoO attestation can be stored in a private frame (e.g., `POOO`) with the binary data.

#### 8.1.3. Container Formats (e.g., MP4, MKV)
- The PoO attestation can be stored in a user-defined atom or element.

### 8.2. Sidecar Files

For formats where embedding is impractical or would alter the content hash, a sidecar file with the same base name and a `.poo` extension is RECOMMENDED. The sidecar file contains the raw binary attestation.

### 8.3. Web and HTTP

For web resources, the PoO attestation MAY be transmitted as:
- A custom HTTP header: `Origin-PoO: <base64url-attestation>`
- A JSON property in API responses: `{ "poo": "<base64url-attestation>" }`
- A link header with `rel="origin-provenance"`

### 8.4. Decentralized Storage

PoO attestations MAY be stored in decentralized systems such as IPFS, Filecoin, or Arweave, with the content identifier (CID) linking to the attestation.

## 9. Security Considerations

### 9.1. Key Management
- The security of the PoO attestation relies entirely on the secrecy of the signing key. Implementations MUST ensure that private keys are stored securely and are not accessible to unauthorized parties.
- Hardware-bound keys are STRONGLY RECOMMENDED for production use.
- Key rotation policies SHOULD be established and followed.

### 9.2. Hash Collision Resistance
- While SHA-256 is collision-resistant, the multi-modal hash combines three components. Implementations MUST ensure that the combination does not introduce vulnerabilities to collision attacks.
- The use of pHash and CLIP-512 placeholders in v3.0 is acknowledged as a temporary measure; production implementations MUST use secure, well-analyzed components.

### 9.3. Replay Attacks
- Without additional measures, an attacker could replay a valid PoO for new data. Implementations SHOULD include a timestamp or nonce in the data being signed to prevent replay.
- The PoO v3.0 format does not currently include a timestamp field; this is a known limitation to be addressed in future versions.

### 9.4. Side-Channel Attacks
- Implementations MUST use constant-time operations for cryptographic comparisons (e.g., `subtle::ConstantTimeEq` in Rust) to prevent timing attacks.
- Memory access patterns SHOULD be inspected to avoid cache-based side channels.

### 9.5. Malicious Content
- PoO v3.0 attests to the content at the time of signing; it does not guarantee that the content is safe or benign. Consumers of attested content MUST apply their own safety checks.

### 9.6. Privacy
- The multi-modal hash may reveal information about the content (e.g., via pHash or CLIP-512). Implementations SHOULD consider whether this leakage is acceptable for their use case.
- PoO v3.0 does not encrypt the attestation; it is intended to be public. Confidentiality requirements MUST be met by other means (e.g., encrypting the content itself).

## 10. Privacy Considerations

While PoO v3.0 is designed for transparency and verifiability, it does raise certain privacy concerns:

- **Correlation Risk**: The same key used to sign multiple attestations allows linking those attestations to a common source. Users seeking unlinkability SHOULD use different keys for different contexts or employ group signatures.
- **Metadata Leakage**: The multi-modal hash may inadvertently reveal characteristics of the content (e.g., that an image contains a face, or that an audio segment contains speech). Users with high privacy requirements SHOULD evaluate whether this leakage is acceptable.
- **Minimization**: PoO v3.0 collects only the minimum necessary information to provide provenance: the multi-modal hash and a signature. No personal data or content is stored in the attestation.

## 11. IANA Considerations

This document requests the following IANA assignments:

### 11.1. Custom EXIF Tag
- A request for a private EXIF tag in the range 0xXXYY-0xXXZZ for the storage of PoO v3.0 attestations.

### 11.2. XMP Namespace
- Registration of the XMP namespace `http://origin-network.org/poo/v3.0` with the prefix `origin`.

### 11.3. HTTP Header Field
- Registration of the `Origin-PoO` HTTP header field in the Permanent Message Header Field Registry.

### 11.4. Link Relation Type
- Registration of the link relation type `origin-provenance` for indicating that a resource links to its PoO attestation.

### 11.5. File Extension
- Registration of the `.poo` file extension for sidecar PoO attestation files.

## 12. References

### 12.1. Normative References
- [RFC2119] Bradner, S., "Key words for use in RFCs to Indicate Requirement Levels", BCP 14, RFC 2119, March 1997.
- [RFC8174] Leiba, B., "Ambiguity of Uppercase vs Lowercase in RFC 2119 Key Words", BCP 14, RFC 8174, May 2017.
- [FIPS180-4] National Institute of Standards and Technology, "Secure Hash Standard (SHS)", FIPS PUB 180-4, August 2015.
- [RFC8032] Josefsson, S. and I. Liusvaara, "Edwards-Curve Digital Signature Algorithm (EdDSA)", RFC 8032, January 2017.

### 12.2. Informative References
- [COPYRIGHT] U.S. Copyright Office, "Copyright Law of the United States", Title 17, United States Code.
- [C2PA] Coalition for Content Provenance and Authenticity, "Technical Specification", https://c2pa.org/specifications/specifications/1.2/
- [CLIP] Radford, A., et al., "Learning Transferable Visual Models From Natural Language Supervision", ICML 2021.
- [PHASH] Koval, D., et al., "Perceptual Hashing for Multimedia Content", IEEE Transactions on Multimedia, 2006.
- [TPM] Trusted Computing Group, "TPM 2.0 Library Specification", https://trustedcomputinggroup.org/resource/tpm-library-specification/
- [SGX] Intel Corporation, "Intel Software Guard Extensions (SGX) Developer Reference", https://software.intel.com/content/www/us/en/develop/articles/intel-sgx-developer-reference.html

## 13. Acknowledgments

The authors wish to thank the following individuals and organizations for their contributions to this specification:

- The Origin Network Core Team
- Reviewers from the IETF CFRG (Cryptographic Forum Research Group)
- Members of the W3C Verifiable Claims Working Group
- Contributors to the C2PA (Coalition for Content Provenance and Authenticity) initiative
- Open-source developers of the ed25519-dalek, sha2, and perceptual hashing libraries