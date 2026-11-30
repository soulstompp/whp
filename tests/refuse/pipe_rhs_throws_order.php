<?php function say($l, $v) { echo "[$l]"; return $v; } echo "a\n"; var_dump(say('L', 1) |> say('R', 'nope')); echo "b\n";
