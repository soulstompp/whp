<?php function g($a, $b) { return "$a-$b"; } echo "a\n"; echo call_user_func_array('g', [1, 'a' => 2]), "\n";
