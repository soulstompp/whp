<?php $o = new stdClass; echo "a\n"; var_dump(current($o)); var_dump(key($o)); echo "b\n"; // refused here
