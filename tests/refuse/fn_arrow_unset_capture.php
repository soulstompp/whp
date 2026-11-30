<?php echo "a\n"; $f = fn() => $nope; echo "b\n"; $nope = 5; var_dump($f()); echo "c\n";
