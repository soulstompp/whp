<?php echo "a\n"; var_dump(json_encode(["a\xff" => 1])); echo "b\n"; // refused here
