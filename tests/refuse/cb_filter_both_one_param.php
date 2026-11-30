<?php echo "a\n"; echo json_encode(array_filter(['a' => 1, 'b' => 0], fn($v) => $v, ARRAY_FILTER_USE_BOTH)), "\n"; echo "b\n";
