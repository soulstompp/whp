<?php class P { private $a = 1; protected $b = 2; public $c = 3; } $o = new P; echo "a\n"; var_dump(current($o)); var_dump(key($o)); next($o); var_dump(key($o)); echo "b\n"; // refused here
