<?php $o = new stdClass; $o->x = 1; $o->y = 2; echo "a\n"; var_dump(next($o)); var_dump(current($o)); echo "b\n"; // refused here
