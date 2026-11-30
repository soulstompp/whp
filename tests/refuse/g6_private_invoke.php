<?php
// An object called is its __invoke's call whatever its visibility; called by name, it is not.
class Bar
{
    private function __invoke($x = 1)
    {
        return __CLASS__ . $x . "\n";
    }
}
$b = new Bar;
echo $b();
echo $b(2);
var_dump(is_callable($b));
echo call_user_func($b, 3);
echo array_map($b, [4])[0];
echo $b->__invoke();
