<?php function g($a, $b) { return "$a-$b"; } echo "a\n"; echo call_user_func_array('g', ['a' => 1, 'z' => 2]), "\n";
