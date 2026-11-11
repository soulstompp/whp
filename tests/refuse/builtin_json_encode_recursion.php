<?php $a = [1]; $a[] = &$a; echo "a\n"; var_dump(json_encode($a)); var_dump(json_last_error(), json_last_error_msg()); echo "b\n"; // refused here
