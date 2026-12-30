import { Suspense } from 'react'
import { AuthScreen } from '../_ui/auth'

export const metadata = { title: 'Confirm email' }

export default function Page() {
  return (
    <Suspense fallback={null}>
      <AuthScreen mode="verify" />
    </Suspense>
  )
}
