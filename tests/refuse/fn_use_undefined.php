<?php echo "a\n"; $f = function () use ($nope) { var_dump($nope); }; echo "b\n"; $nope = 5; $f(); echo "c\n";
