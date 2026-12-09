<div align="right">

**English** · [Bahasa Indonesia](README.id.md)

</div>

# Praktikin: a solo doctor's practice that runs without internet, with encrypted records

[![Tauri](https://img.shields.io/badge/Tauri-24C8D8?style=flat-square&logo=tauri&logoColor=white)](#tech-stack)
[![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](#tech-stack)
[![Svelte](https://img.shields.io/badge/Svelte-FF3E00?style=flat-square&logo=svelte&logoColor=white)](#tech-stack)
[![SQLite](https://img.shields.io/badge/SQLite-003B57?style=flat-square&logo=sqlite&logoColor=white)](#tech-stack)

Praktikin manages one practice: queues, SOAP medical records, prescriptions with drug-interaction warnings, billing and rates, drug stock, referrals and printed letters, with encrypted patient data and controlled access rights. The receptionist registers patients and manages the queue. The doctor opens the record, writes the SOAP note, prescribes with allergy and interaction checks, then closes the visit. Billing, drug stock and letters are produced from the same visit. Everything is stored locally, encrypted, and backed up on a schedule.

**Product form:** an offline desktop application (Tauri with a Rust core and a Svelte interface) for an independent doctor's practice or primary clinic, with an encrypted SQLite database on the clinic computer and scheduled backups.

> **Legal note.** Patient records are sensitive health data. The legal requirements that apply to storing, retaining, sharing and exporting them (medical-record retention periods, patient consent, personal-data protection rules) have **not** been checked. The owner must confirm them with legal counsel before the application is used with real patients.

## Table of contents

- [Background](#background)
- [Roles and permissions](#roles-and-permissions)
- [Features](#features)
- [Benefits](#benefits)
- [Design reference](#design-reference)
- [Architecture](#architecture)
- [Tech stack](#tech-stack)
- [Data model](#data-model)
- [Key flows](#key-flows)
- [Security and reliability](#security-and-reliability)
- [Testing](#testing)
- [Development phases](#development-phases)
- [Customization](#customization)
- [Status](#status)
- [Getting started](#getting-started)
- [Author](#author)

## Background

Medical records live in paper folders or spreadsheets without a password. Allergy history is not visible when prescribing, drug stock is counted by hand, and rates differ between general and insured patients. The clinic's internet cannot be relied on, while patient data is highly sensitive.

A small practice needs a system that keeps running when the internet is down and does not hand patient data to anyone else. Tidy records speed up examinations, reduce prescribing errors and ease billing and reporting.

## Roles and permissions

One client per installation, not multi-tenant: one practice, one encrypted database file on one main computer. Roles are access control inside that practice and are enforced in the Rust core: every Tauri command checks the signed-in user's role before touching data. Hiding a screen in the Svelte interface is never the control.

| Role | Who | Can | Cannot |
| --- | --- | --- | --- |
| **Doctor** | The practising doctor | Open and write medical records, sign notes and addenda, prescribe, order letters, view allergy and interaction warnings, export a patient's data on request, view clinical reports | Delete a signed note, change the audit log, change rates or manage users |
| **Nurse** | Clinic nurse | Record vital signs and the queue status, view the record of patients in their queue, prepare (not sign) the note draft | Sign notes, prescribe, see billing, change rates |
| **Receptionist** | Front desk | Register patients, manage the queue and appointments, see identity, queue and billing status | See SOAP content, diagnoses or prescriptions, edit stock |
| **Cashier** | Billing staff (may be the receptionist) | Create and settle bills, issue receipts, record payments, receivables, reversing receipts | See SOAP content, give discounts without the special access right, change rates |
| **Owner** | The practice owner (may be the doctor) | Rates, formulary, interaction table, letter templates, users and roles, stock write-offs, backups and restore, financial reports | Read medical records unless also the doctor, delete or alter the audit log |

Access rights are fixed per role and enforced on every call in the Rust core. Every record opening is written to the audit log (who, which patient, when); sensitive actions (discount, bill reversal, stock write-off, patient-data export, backup restore, role change) also record a reason. The audit log cannot be edited or deleted from the application.

## Features

**Registration and queue**
- Patient data with a unique medical record number; searching by name and date of birth warns of a possible duplicate before saving, and two records can be merged only by the owner with an audit entry.
- A daily queue with the statuses waiting, called, examined, done; an urgent patient can go first with a recorded reason.
- Optional timed appointments; a patient who does not come is marked without deleting the appointment.
- A patient called twice and absent is returned to the end of the queue once, then marked absent.
- Queue numbers restart each day and a number is never reused within the day.

**SOAP medical record**
- Subjective, objective, assessment and plan notes; structured vital signs (temperature, pulse, blood pressure, SpO2) with plausible-range validation that warns rather than blocks.
- Allergies appear as a red banner on every visit screen; it cannot be hidden.
- Diagnoses with ICD-10 codes from a local list; the assessment is required before a note is signed.
- A signed note becomes locked; corrections go through an addendum stamped with time and author, not by overwriting.
- A visit draft autosaves every few seconds so nothing is lost in a power cut, and a recovered draft is clearly marked.
- A patient's history view lists previous visits, diagnoses and prescriptions in time order.

**Prescriptions and interaction checks**
- Drugs from the local formulary with dose, instructions and quantity; available stock is visible while prescribing.
- Allergy check: a drug in the same class as the patient's allergy raises a critical warning that asks for a written reason (it warns, it does not block).
- A simple interaction check from a drug-pair table the owner maintains; the table does not replace the doctor's judgement and its version is shown on the warning.
- A drug that is expired, or has no stock, is flagged at prescribing time; a prescription can still be written for a drug bought elsewhere.
- Prescriptions are printed or made into a PDF; compounded drugs are recorded per component.

**Billing and rates**
- Rates for examinations, procedures and drugs; general and insured patient groups with different rates.
- A bill is created from the visit; a discount needs a reason and a special access right.
- Payment by cash, transfer or card is recorded manually (no payment system is integrated); partial payment and receivables are supported.
- Receipts are numbered in sequence without gaps; a cancellation creates a reversing receipt, not a deletion.
- Money is integer rupiah.

**Drug stock**
- Receiving drugs with batch number and expiry date; issuing follows the nearest expiry first.
- Expired drugs cannot be prescribed or issued; a warning comes 60 days before.
- A stocktake with differences and a reason recorded; a minimum level produces an order list.
- A write-off of expired or damaged drugs is owner-only and carries a reason.

**Referrals and letters**
- Referral letters, sick notes and certificates of health from templates with visit data; the doctor reviews and signs before printing, and a reprint is marked as a copy.
- Letters are numbered in sequence.

**Backup and recovery**
- A scheduled encrypted backup to an external disk or a target folder; a failed or overdue backup shows a warning on screen.
- Restore is an owner-only action that checks the backup's integrity before replacing anything and keeps the current file aside.

**Privacy and access rights**
- The doctor sees medical records; the receptionist only sees identity, queue and billing, not the SOAP content.
- Every record opening is logged in the audit log (who, which patient, when); the log cannot be changed from the app.
- Exporting patient data for a patient's request is done by the doctor and recorded.
- No patient data leaves the computer: there is no cloud sync, analytics or AI feature.

**Administration**
- Users, roles and password changes; a locked-out user is unlocked by the owner.
- Practice letterhead, rates, formulary, the local diagnosis list and the interaction table are maintained by the owner.

## Benefits

**For the practice owner:** neat and safe records, safer prescribing, stock and billing without double notes, and it keeps working when the internet is down.

**For patients:** history and allergies are taken into account, an orderly queue, and letters done on the spot.

## Design reference

Follows `../../refrensi-design/web/dashboard/dashboard-pulse-clinic-consultation.png`. What the image shows: a white sidebar with menu groups (Overview, Care, Consulting Room, Account) holding Today, Patients, Appointments, Queue, Prescriptions, Referrals; a patient-name header with age and record number; a pink allergy banner above the visit content; a SOAP note card with four fields and Save draft and Sign note (black) buttons; a right panel with a Draft-status medicine and a critical warning that asks for a written reason, requested tests, and diagnoses with an ICD code; a previous-visits list with Signed badges; an almost monochrome palette with red only for danger. Borrowed: the permanent allergy banner, warnings that warn but do not block, note signing, and the calm, low-colour style. A style reference, not a copy.

## Architecture

```mermaid
flowchart LR
    A["Svelte UI"] -- "Tauri commands" --> B["Rust core<br/>(role checks)"]
    B --> C[("SQLite + SQLCipher<br/>one file")]
    B --> D["PDF and print module"]
    B --> E["Audit log<br/>dedicated, append-only table"]
    B --> F["Encrypted backup scheduler"] --> G["External disk"]
    B --> H["System credential store<br/>(database key)"]
```

## Tech stack

The user works on one computer in the examination room, often without internet, with data that must not leave. The app must be light on an old computer and run without a server.

| Layer | Technology | Why |
| --- | --- | --- |
| Desktop app | Tauri 2 (Rust) | A small package and frugal on memory on an old clinic computer; no bundled browser as heavy as Electron. |
| UI | Svelte 5 with Vite and TypeScript | A light, responsive UI for long record forms. |
| Database | SQLite encrypted with SQLCipher (`rusqlite`) | One local file, no server, encrypted at rest; suits a single computer. |
| Encryption key | Derived from a password and kept in the system credential store | A stolen database file cannot be opened. |
| Backup | Scheduled encrypted export to an external disk or target folder | Recovery after a computer failure without depending on the internet. |
| Print and PDF | PDF generation on the Rust side | Prescriptions and letters print with no outside service. |
| Quality | `cargo test`, clippy, rustfmt, Vitest, svelte-check | Tests and static checks in CI. |

## Data model

Patient, Allergy, Appointment, QueueEntry, Visit, SOAPNote, Addendum, VitalSigns, Diagnosis, Drug, Batch, StockMovement, Prescription, PrescriptionItem, InteractionPair, Rate, Bill, Payment, Referral, Letter, Backup, User, AuditLog.

## Key flows

- **Visit:** registered → queued → called → examined → note signed → prescription and bill → paid → done.
- **Correction:** a signed note is never edited; an addendum is added with time and author.
- **Prescribing:** allergy and interaction checks run first; a critical warning needs a written reason to continue.
- **Billing:** a bill from the visit → payment (full, partial or receivable) → receipt; a reversal creates a reversing receipt.
- **Stock:** receive with batch and expiry → issue nearest expiry first → expired batches blocked → write-off by the owner.
- **Backup:** scheduled encrypted export → integrity check → warning if it fails or is overdue; restore keeps the current file aside.
- Branches: Absent, Cancelled, Correction by addendum, Bill reversed. Every record opening and change goes into the audit log.

## Security and reliability

- Patient data is encrypted at rest; user passwords are hashed with a slow algorithm and temporarily locked after repeated failures.
- Access rights per role are checked in the Rust core, not just hidden in the UI.
- The audit log is append-only and protected from deletion by ordinary users.
- The database key is never stored in the repository or in plain configuration.
- No patient data is sent to outside services, including AI; any feature that sends data out is out of scope.
- A scheduled encrypted backup with a restore test; a backup failure raises a warning on screen.
- Disk writes use transactions so a power cut cannot corrupt the record.
- The Tauri window uses a restrictive content-security policy and minimal capabilities.

## Testing

- Unit tests for rates, batch stock and expiry, and allergy and interaction checks.
- Note locking and addendum tests.
- Restore-from-backup tests; a power-failure test while saving.
- Access rights per role against every command.
- Encryption tests: a file without the key is unreadable.
- Schema migration tests on old data.

Currently there are two Rust tests for the encrypted database (readable with the right key, unreadable with a wrong one) and three Vitest tests for money formatting; the rest are planned with each phase.

## Development phases

1. Patients, queue and visits with encrypted SOAP notes.
2. Prescriptions, formulary, allergy and interaction checks.
3. Billing, rates, batch drug stock and printed letters.
4. Scheduled backup, a full audit log, patient-data export and reports.

## Customization

Practice name, logo, letterhead, rates, formulary, letter templates, the local diagnosis list, the interaction table, backup schedule and number format, through configuration. One client per installation, not multi-tenant. The applicable legal requirements for health data must be confirmed by the owner with legal counsel before real use.

## Status

The project skeleton is installed and verified: a Svelte 5 interface, a Tauri 2 Rust core with an SQLCipher database helper, tests and CI. Features are not implemented yet. The Tauri window itself was not launched and no installer was built; only the frontend build and the Rust tests were run.

## Getting started

### Requirements

- Node.js 24+ and npm
- Rust (stable) with Cargo
- On Linux, the Tauri system libraries (WebKitGTK and GTK); on macOS, the Xcode command-line tools. A C compiler, `perl` and `make` are needed because SQLCipher and OpenSSL are built from source.

### Frontend

```bash
npm install
npm run check
npm test
npm run build
```

### Rust core

```bash
cd src-tauri
cargo test          # the first build compiles OpenSSL and SQLCipher and takes several minutes
```

### Run the desktop app

```bash
npm run tauri dev
```

Not yet run on the development machine.

### Deployment

The installer is built with `npm run tauri build` on the target operating system. Containerisation is not used; any server-side packaging is done by hand by the owner.

## Author

**Rizky Eka Haryadi**  
[GitHub](https://github.com/Rizky28eka) · [LinkedIn](https://www.linkedin.com/in/rizky28eka/) · [Portfolio](https://heyeka.io)
