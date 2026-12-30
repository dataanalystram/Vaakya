import React from 'react'

/** Payload's password form is off (custom auth). Admins sign in on the app's sign-in page. */
export function AdminSignIn() {
  return (
    <div style={{ marginTop: 24, display: 'grid', gap: 12 }}>
      <p style={{ margin: 0 }}>Admins sign in with the same secure sign-in as everyone else (password + optional two-step code, email code or Google).</p>
      <a className="btn btn--style-primary btn--size-large" href="/sign-in?next=/admin" style={{ textAlign: 'center' }}>
        Continue to sign in
      </a>
    </div>
  )
}
