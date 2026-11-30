<?php
$f = static function () { return 1; };
var_dump(Closure::bind($f, new stdClass));
var_dump($f->bindTo(new stdClass));
var_dump(Closure::bind($f, new stdClass, 'stdClass'));
$g = Closure::bind($f, null);
var_dump($g());
echo "end\n";
