import { Suspense } from 'react'
import { AuthScreen } from '../_ui/auth'

export const metadata = { title: 'Reset password' }

export default function Page() {
  return (
    <Suspense fallback={null}>
      <AuthScreen mode="forgot" />
    </Suspense>
  )
}
