import Link from 'next/link';

export function MetaFrameStudies() {
  return <section aria-label="Analytics.SML" className="flex flex-wrap items-center gap-x-6 gap-y-2 rounded-xl border border-teal-200 bg-teal-50 px-5 py-4 text-sm">
    <h2 className="mr-auto font-semibold text-teal-950">
      <Link href="/doctrine/shell?component=analytics.sml" className="hover:underline">Analytics.SML</Link>
    </h2>
    <Link href="/analytics/gql?model=measure" className="font-medium text-teal-900 hover:underline">Measure a GQL result →</Link>
    <Link href="/doctrine?view=designer" className="font-medium text-teal-900 hover:underline">GQL designer →</Link>
    <Link href="/doctrine?view=model" className="font-medium text-teal-900 hover:underline">Build a Model →</Link>
    <Link href="/doctrine/features" className="font-medium text-teal-900 hover:underline">Check Doctrine 038 →</Link>
  </section>;
}
