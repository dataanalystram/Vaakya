import type { Field } from 'payload'

/** Values not backed by a real measurement/customer are flagged and only shown in preview, never in production. */
export const placeholderField: Field = {
  name: 'isPlaceholder',
  type: 'checkbox',
  defaultValue: false,
  admin: { description: 'Not real yet (unmeasured number / sample quote). Shown only in preview, hidden on the live site.' },
}
