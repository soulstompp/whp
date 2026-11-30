<?php
// Every callable as the error handler: a closure, an arrow function, a static method by name and
// by array, a method of an object, an object with __invoke, a first-class callable and one of
// PHP's own functions; what set_error_handler() and get_error_handler() give back for each.
class C {
    public $tag = 'obj';
    static function h($n, $s) { echo "C::h $s\n"; return true; }
    function m($n, $s) { echo "m {$this->tag} $s\n"; return true; }
    function __invoke($n, $s) { echo "invoke $s\n"; return true; }
}
function named($n, $s, $file, $line) { echo "named $n $s $line\n"; return true; }
$f = function ($n, $s, $file, $line) { echo "closure $n $s $line\n"; return true; };
var_dump(set_error_handler($f));
var_dump(get_error_handler() === $f);
$x = $u1;
$g = fn($n, $s) => print("arrow $n $s\n");
var_dump(set_error_handler($g) === $f);
$x = $u2;
var_dump(set_error_handler('C::h') === $g);
$x = $u3;
var_dump(set_error_handler(['C', 'h']));
$x = $u4;
$o = new C;
var_dump(set_error_handler([$o, 'm']));
$x = $u5;
var_dump(set_error_handler(new C));
$x = $u6;
var_dump(get_error_handler());
var_dump(set_error_handler(named(...)));
$x = $u7;
var_dump(set_error_handler('\C::h'));
$x = $u8;
var_dump(get_error_handler());
set_error_handler('printf');
$x = $u10;
echo "\n";
var_dump(get_error_handler());
for ($i = 0; $i < 9; $i++) restore_error_handler();
$x = $u11;
var_dump(get_error_handler());
restore_error_handler();
var_dump(get_error_handler());
function t($c) {
    try {
        var_dump(set_error_handler($c));
    } catch (TypeError $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
t('nope');
t('C::nope');
t('D::h');
t(['C', 'nope']);
t([new C, 'nope']);
t(['C']);
t(['C', 'h', 'x']);
t([1, 'h']);
t(new stdClass);
t(1);
echo "end\n";
