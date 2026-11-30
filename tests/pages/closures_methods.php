<?php
$c = function () {};
foreach (['__invoke','bind','bindTo','call','fromCallable','__construct','nope','BINDTO'] as $m) {
  echo $m, ' ', var_export(method_exists($c, $m), true), ' ', var_export(method_exists('Closure', $m), true), ' ',
   var_export(is_callable([$c, $m]), true), ' ', var_export(is_callable(['Closure', $m]), true), ' ', var_export(is_callable('Closure::' . $m), true), "\n";
}
print_r(get_class_methods($c));
print_r(get_class_methods('Closure'));
$f = strlen(...);
echo var_export(method_exists($f, '__invoke'), true), "\n";
