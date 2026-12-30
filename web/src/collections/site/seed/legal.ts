/** Legal pages — original drafts written for Vaakya. MUST be reviewed by counsel before launch (flagged in the CMS). */
export const LEGAL = [
  {
    title: 'Privacy policy',
    slug: 'privacy',
    summary:
      'We collect what we need to run Vaakya and nothing more. Your videos are processed to make captions and are deleted on a schedule you can see. We do not sell your data or use it to train models without asking. You can download or delete your data at any time. This covers India’s Digital Personal Data Protection Act 2023 and the EU/UK GDPR.',
    effectiveDate: '2026-12-23T00:00:00.000Z',
    body: `
## Draft notice
This policy is a working draft prepared before launch and will be reviewed by a lawyer. Where it says "Vaakya", "we" or "us", it means the company that operates Vaakya; the registered name and address will be added here before launch.

## What this covers
This policy explains how we handle personal data when you use the Vaakya website, web app and mobile or desktop apps. It is written to meet India’s Digital Personal Data Protection Act, 2023 ("DPDP Act") and, for people in the EU, EEA or UK, the General Data Protection Regulation ("GDPR").

## What we collect and why
- **Account data** — email address, name if you give it, sign-in method. Purpose: to create and secure your account.
- **Your media and projects** — videos, audio, captions and edits you upload. Purpose: to produce captions, trims and exports you ask for.
- **Billing data** — plan, payments and invoices. Card details are handled by our payment provider; we never see full card numbers.
- **Usage data** — minutes used, features used, device type. Purpose: to show your minute meter, prevent abuse and improve the product.
- **Optional profile answers** — age band, role, languages, how you heard of us. Every question is optional. Purpose: to set sensible defaults and understand who uses Vaakya, shown to our team only in groups of at least 10 people.
- **Website analytics** — page views and button clicks on this website, collected without cookies, without IP addresses and without linking them to you. If your browser sends Global Privacy Control or Do-Not-Track, we collect nothing.

## Legal bases (GDPR) and consent (DPDP Act)
We process account, media and billing data to perform our contract with you. We process usage and security data for our legitimate interest in running a safe service. Optional profile answers are processed only with your consent, which you can withdraw at any time from Settings. Under the DPDP Act we rely on your consent given at sign-up for clearly stated purposes, and on legitimate uses permitted by the Act.

## How your media is processed
By default, speech recognition and transliteration run on our own servers using our own models. If you connect your own AI provider key, the audio for those jobs is sent to the provider you choose, under their terms. If you use a local model, it never leaves your device.

## How long we keep things
Uploaded media is deleted automatically after the retention period of your plan (for example 3 days on the free plan). Project data (captions and edits) is kept while you use it and deleted after a period of inactivity shown in Settings. Billing records are kept as long as tax law requires.

## Children
You must be at least 13 to use Vaakya. If you are under 18, we need verifiable consent from a parent or guardian before processing your data, as the DPDP Act requires, and we do not track or target advertising at children.

## Your rights
You can access, correct, download and delete your data, withdraw consent, and nominate someone to act for you (DPDP Act). In the EU/UK you can also object to processing, restrict it and complain to your data protection authority. Use Settings → Privacy, or write to our Grievance Officer (contact details will be published here before launch). We answer within 30 days.

## Sharing
We share data only with service providers who help us run Vaakya (hosting, payments, email), under contracts that limit what they can do with it, and when the law requires. We never sell personal data.

## International transfers
Data may be stored outside your country, for example in Cloudflare’s network. Where GDPR applies we use Standard Contractual Clauses or an equivalent safeguard.

## Security
We encrypt data in transit and at rest, keep keys you give us in your device keychain by default, and limit staff access. If a breach affects you, we will tell you and the authorities as the law requires.

## Changes
If we change this policy in a way that matters, we will tell you before it takes effect.
`,
  },
  {
    title: 'Terms of service',
    slug: 'terms',
    summary: 'Use Vaakya fairly, keep the rights to what you upload, and do not use it for anything illegal. Plans give you a clear number of minutes; we explain what happens when you run out, upgrade or cancel.',
    effectiveDate: '2026-12-23T00:00:00.000Z',
    body: `
## Draft notice
These terms are a draft for review by a lawyer before launch.

## Your account
You need an account to use the app. Keep your sign-in secure and tell us if you think someone else used it. You can be signed in on more than one device; each plan lists a sensible limit.

## Your content
You keep all rights to the videos, audio and text you upload. You give us permission to process them only to provide the features you use. You promise you have the right to upload them.

## Minutes and plans
Each plan gives you a number of minutes per period. Captions and Auto Trim share the same minutes. Minutes are counted from the length of audio we process. If a job fails on our side, its minutes are returned. Unused minutes on a subscription do not carry into the next month, except that they count towards an upgrade as described on the pricing page. Top-up minutes do not expire.

## Your own AI keys
If you connect your own provider key or local model, those jobs do not use your plan minutes, up to the fair-use limit of your plan. You are responsible for your agreement and charges with that provider.

## Fair use
Do not use Vaakya to break the law, infringe others’ rights, harass people, or overload or reverse-engineer the service. We may suspend accounts that do, after warning you where we can.

## Payments
Prices include GST where shown. Subscriptions renew until you cancel. In-app purchases on iOS and Android follow the store’s rules. See the refund policy for refunds.

## Changes and availability
We work hard to keep Vaakya available but cannot promise it will never be down. If we change these terms in a way that matters, we will tell you first.

## Liability
To the extent the law allows, our liability is limited to what you paid us in the 12 months before a claim. Nothing here limits rights you have under consumer law.

## Law
These terms are governed by the laws of India. Courts details will be added before launch.
`,
  },
  {
    title: 'Refund policy',
    slug: 'refunds',
    summary: 'If something we charged you for did not work, we refund it. Unused passes can be refunded within 7 days if you have used less than a quarter of the minutes.',
    effectiveDate: '2026-12-23T00:00:00.000Z',
    body: `
## Draft notice
This policy is a draft for review before launch.

## When you get a refund
- **Failed jobs**: minutes for jobs that fail on our side are returned automatically.
- **Accidental purchases**: if you bought a pass or subscription by mistake and used less than 25% of its minutes, ask within 7 days for a full refund.
- **Double charges or billing errors**: always refunded in full.

## Subscriptions
You can cancel at any time; you keep your plan until the end of the period you paid for. We do not refund partial months unless the law requires it or something went wrong on our side.

## App store purchases
Purchases made through the App Store or Google Play are refunded by Apple or Google under their policies. We will help you with the request.

## How to ask
Use Settings → Billing → Request a refund, or contact support. Refunds go back to the original payment method within 5–10 working days of approval.
`,
  },
  {
    title: 'Cookie notice',
    slug: 'cookies',
    summary: 'This website does not use advertising or tracking cookies. The app uses only the cookies it needs to keep you signed in.',
    effectiveDate: '2026-12-23T00:00:00.000Z',
    body: `
## Website
Our website analytics work without cookies: a random id is kept in your browser tab’s session storage and disappears when you close the tab. If we enable Cloudflare Web Analytics, it is also cookie-less. We do not use advertising cookies.

## App
When you sign in, we set strictly necessary cookies to keep your session secure. They are not used for tracking.

## Your choices
Because we only use strictly necessary cookies, there is no cookie banner. If your browser sends Global Privacy Control or Do-Not-Track, our website analytics send nothing at all.
`,
  },
]
