<?php
function f9_last($k) {
    $l = error_get_last();
    echo "  $k: ", $l === null ? 'none' : $l['type'] . ' ' . $l['message'], "\n";
}
function f9_battery($tag) {
    echo "== $tag, error_reporting ", error_reporting(), "\n";
    f9_last('before');
    $a = [];
    $x = $a['k'];
    f9_last('a warning');
    $y = strlen(null);
    f9_last('a deprecation');
    $z = array_pop(explode(',', 'a,b'));
    f9_last('a notice');
    trigger_error('tw', E_USER_WARNING);
    f9_last('E_USER_WARNING');
    trigger_error('tn', E_USER_NOTICE);
    f9_last('E_USER_NOTICE');
    trigger_error('td', E_USER_DEPRECATED);
    f9_last('E_USER_DEPRECATED');
}
class F9D {
    function __construct(public $tag) {}
    function __destruct() { f9_battery("destructor {$this->tag}"); }
}
function f9_shutdown() {
    register_shutdown_function(function () {
        f9_battery('shutdown');
        set_error_handler(function ($n, $s) { echo "  handler $n $s\n"; return true; });
        f9_battery('shutdown, a handler set in it');
        restore_error_handler();
        $local = new F9D('of a local');
        $GLOBALS['f9_made'] = new F9D('at the end');
    });
}
