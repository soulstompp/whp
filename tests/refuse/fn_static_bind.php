<?php $f = static function () { return 1; }; echo "a\n"; $g = Closure::bind($f, new stdClass); var_dump($g); echo "b\n"; // refused here
