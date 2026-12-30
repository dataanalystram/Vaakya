import { Suspense } from 'react'
import { AuthScreen } from '../_ui/auth'

export const metadata = { title: 'Sign in' }

export default function Page() {
  return (
    <Suspense fallback={null}>
      <AuthScreen mode="sign-in" />
    </Suspense>
  )
}
