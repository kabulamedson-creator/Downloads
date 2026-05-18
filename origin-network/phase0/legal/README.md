# Legal Framework for The Origin Network v3.0

## 1. PoO ≠ Copyright: A Fundamental Decoupling

The Proof of Origin (PoO) v3.0 attestation is **not** a copyright claim, license, or permission grant. It is a **cryptographic statement of fact** about the provenance and lineage of a digital asset. This distinction is critical for legal interoperability across jurisdictions and use cases.

### 1.1. What PoO Attests To

PoO v3.0 attests only to:
- That a specific piece of digital content (as defined by its input to the multi-modal hash pipeline) existed at a certain point in time.
- That the content was processed through a defined cryptographic procedure involving a specific hardware-bound or software signer.
- That the resulting attestation has not been altered since its creation.

### 1.2. What PoO Does NOT Attest To

PoO v3.0 does **not** attest to:
- Ownership of intellectual property rights in the content.
- Authorization to use, copy, modify, or distribute the content.
- The legality, authenticity, or truthfulness of the content's subject matter.
- Any endorsement or affiliation with the attesting party.

### 1.3. Legal Implications

Because PoO is a statement of fact rather than a rights grant, it:
- Can coexist with copyright, copyleft, or public domain status.
- Does not create licensing obligations or restrictions.
- May be used as evidence in legal proceedings regarding authenticity or timeline, but does not determine rights.
- Is subject to data protection regulations (GDPR, CCPA) when it contains or is linked to personal data, but the attestation itself is considered non-personal if properly anonymized.

## 2. Jurisdictional Routing Matrix

To address the global nature of digital content, PoO v3.0 includes a mechanism for specifying applicable legal frameworks via a Policy URI (see Section 3). The following matrix provides guidance on which jurisdictions' laws may apply based on common factors:

| Factor | Possible Jurisdictions | Applicable Laws |
|--------|------------------------|-----------------|
| Creator's residence | Any country | Local copyright, data protection, cybercrime laws |
| Server/host location | Any country | Local data sovereignty, lawful interception, e-commerce laws |
| Primary audience location | Any country | Consumer protection, advertising, media laws |
| Content subject matter | Varies | Sector-specific regulations (health, finance, etc.) |
| Policy URI specified | As indicated in URI | The laws referenced by the Policy URI |

### 2.1. Conflict of Laws

In cases where multiple jurisdictions' laws may apply, the following hierarchy is RECOMMENDED for determining governing law:
1. Explicit choice of law in a binding contract between parties.
2. The jurisdiction specified in the Policy URI (if present and valid).
3. The jurisdiction with the most significant relationship to the attestation (considering creation, storage, and primary use).
4. The jurisdiction of the verifier, if the attestation is being used in a legal proceeding.

## 3. Policy URI Mutability & GDPR Erasure Compliance

The Policy URI field in the PoO attestation (reserved for future use) is designed to point to a machine-readable document that specifies the applicable legal and usage policies for the attested content.

### 3.1. Mutability

The Policy URI itself is **not** part of the signed data in the current PoO v3.0 format. Therefore:
- Changing the Policy URI does not invalidate the PoO attestation.
- The URI MAY be updated over time to reflect evolving policies or legal circumstances.
- Implementations SHOULD provide mechanisms to update the Policy URI in sidecar files or metadata stores without altering the content hash.

### 3.2. GDPR Erasure (Right to be Forgotten)

Under Article 17 of the GDPR, data subjects have the right to request erasure of their personal data. PoO v3.0 interacts with this right as follows:

- **Attestation Data**: The PoO attestation itself (multi-modal hash, signature, public key) does not contain personal data. Therefore, there is no personal data to erase within the attestation.
- **Linked Content**: If the attested content contains personal data, erasure of that content does not affect the validity of the PoO attestation for the historical state of the content. The attestation remains a valid record of what the content was at the time of attestation.
- **Policy URI**: If the Policy URI points to a document containing personal data (e.g., a list of authorized users), that document MAY be subject to erasure requests. However, the URI itself is just a reference; erasing the target does not break the PoO attestation.

### 3.3. Implementation Guidance

To comply with GDPR erasure requests:
1. Separate the PoO attestation from any personal data storage.
2. When personal data is erased, retain the PoO attestation as a historical record (if legally permissible) or destroy it only if required by law or policy.
3. Update any Policy URI documents to remove references to erased personal data.
4. Maintain logs of erasure requests for compliance auditing.

## 4. Additional Legal Considerations

### 4.1. Evidence and Admissibility
PoO attestations MAY be admissible as evidence in legal proceedings to demonstrate:
- The existence of a digital file at a specific point in time.
- That the file has not been altered since the attestation was created.
- The use of a specific signing mechanism (if relevant to the case).

### 4.2. Liability and Disclaimers
Implementers and distributors of the PoO v3.0 SDK SHOULD include appropriate disclaimers stating that:
- The SDK is provided "as is" without warranties of merchantability or fitness for a particular purpose.
- The PoO attestation does not confer any legal rights or permissions.
- Users are responsible for ensuring their use of the SDK complies with applicable laws.

### 4.3. Insurance and Risk Management
Entities relying on PoO for high-value transactions (e.g., art sales, AI model licensing) SHOULD consider:
- Obtaining appropriate insurance coverage for reliance on cryptographic attestations.
- Conducting regular third-party security audits of their PoO implementation.
- Establishing clear incident response procedures for potential key compromises or algorithm vulnerabilities.

## 5. References

- [GDPR] Regulation (EU) 2016/679 of the European Parliament and of the Council of 27 April 2016 on the protection of natural persons with regard to the processing of personal data and on the free movement of such data.
- [CCPA] California Consumer Privacy Act of 2018 (Cal. Civ. Code §§ 1798.100-1798.199).
- [BERNE] Berne Convention for the Protection of Literary and Artistic Works, as amended.
- [WIPO] World Intellectual Property Organization Copyright Treaty (WCT).
- [eIDAS] Regulation (EU) No 910/2014 on electronic identification and trust services for electronic transactions in the internal market.
