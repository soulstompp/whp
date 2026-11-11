<?php $a = [1, 2]; echo "a\n"; var_dump(end($a ?: [])); var_dump(current($a)); echo "b\n"; // refused here
