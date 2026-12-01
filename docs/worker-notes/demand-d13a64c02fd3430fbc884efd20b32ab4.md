I will inspect the gate's check-command structure and run the lint checker.
I will split plain `&&` check invocations so set -e stops on failures.
I will make only the task-authorized lint fixes and verify the fault and green gate behaviors.
The gate's lint `&&` check is now two independent commands; the conditional `&&` remains unchanged.
The initial temporary comment did not trigger lint, so I inspected the rule and used a comment containing the exact `noqa` token.
That injected fault made the gate exit 1 at lint standard v1; I removed it and confirmed the clean gate ends with GATE GREEN.
