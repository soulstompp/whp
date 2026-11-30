<?php echo "a\n"; echo json_encode(array_filter(['a' => 1], fn($k, $v) => true, ARRAY_FILTER_USE_KEY)), "\n"; echo "b\n";
