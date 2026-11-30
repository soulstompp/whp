<?php
$c = function () {
    return 1;
};
$scope = "AAAA";
$scope = "{$scope}BBBB";
var_dump($c->bindTo(new stdClass, $scope));
var_dump(Closure::bind($c, null, "\\Nope\\X"));
var_dump(error_get_last()['message']);
$s = static function () {
    return 2;
};
var_dump($s->bindTo(new stdClass, "Nope"));
set_error_handler(function ($n, $m) {
    echo "handler: $m\n";
    return true;
});
var_dump($c->bindTo(null, "Nope3"));
var_dump(@$c->bindTo(null, "Nope4"));
