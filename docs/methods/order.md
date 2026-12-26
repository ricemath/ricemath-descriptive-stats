# Methods: order

## sort_values

Sorts `data` ascending in place, in the IEEE total order (`-0` before `+0`). Rejects NaN and infinite values and lengths that `T` cannot count. Definition of sorting; no source needed.

## median

Sorts `data` in place. Odd `n`: the middle value. Even `n`: the midpoint of the two middle values (`a / 2 + b / 2` when `a + b` would overflow). Equals quantile type 2 and type 7 at `p = 1/2`. Definition of the median.

## rank

Writes ranks from 1 to `out`. `order` receives the sort of positions (ties in position order). Values that compare equal (`-0` and `+0` too) form a tie group, and `TieMethod` picks the rank of the group: average, minimum, maximum, dense or ordinal. Ranks are exact integers or half integers. `data` is not changed. Definition of ranking with tie rules.
