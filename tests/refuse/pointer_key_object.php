<?php $o = new stdClass; $o->x = 1; echo "a\n"; var_dump(key($o)); echo "b\n"; // refused here
