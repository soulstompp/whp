<?php echo "a\n"; echo json_encode(array_filter(['a' => 1, 'b' => 0], fn($v) => $v, 99)), "\n"; echo "b\n";
