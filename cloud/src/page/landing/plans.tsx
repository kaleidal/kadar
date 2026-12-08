import { limits, type Limits } from "../../shares/plans";

const size = (bytes: number) => (bytes >= 1000 ** 3 ? `${bytes / 1000 ** 3} GB` : `${bytes / 1000 ** 2} MB`);
const length = (seconds: number) => (seconds >= 3600 ? `${seconds / 3600} hour` : `${seconds / 60} minutes`);

const perks = (plan: Limits) => [
  `${size(plan.storage)} of shared clips`,
  `Clips up to ${length(plan.seconds)} and ${size(plan.upload)}`,
  plan.days === null ? "Links that never expire" : `Links last up to ${plan.days} days`,
  ...(plan.backup ? ["Every clip backed up on its own"] : []),
];

function Plan({ name, price, per, plan }: { name: string; price: string; per?: string; plan: Limits }) {
  return (
    <div class="plan">
      <h3>{name}</h3>
      <p class="price">
        {price}
        {per && <span>{per}</span>}
      </p>
      <ul>
        {perks(plan).map((perk) => (
          <li>{perk}</li>
        ))}
      </ul>
    </div>
  );
}

export function Plans() {
  return (
    <section class="plans" id="plans">
      <h2>Free, unless you want forever.</h2>
      <div class="tiers">
        <Plan name="Free" price="$0" plan={limits.free} />
        <Plan name="Plus" price="$4" per="a month, or $40 a year" plan={limits.paid} />
      </div>
    </section>
  );
}
