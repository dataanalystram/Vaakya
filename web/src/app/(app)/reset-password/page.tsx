import { Suspense } from 'react'
import { AuthScreen } from '../_ui/auth'

export const metadata = { title: 'New password' }

export default function Page() {
  return (
    <Suspense fallback={null}>
      <AuthScreen mode="reset" />
    </Suspense>
  )
}
