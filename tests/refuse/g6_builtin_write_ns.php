<?php
// In a namespace, an unqualified built-in's name may be the namespace's function: PHP calls it,
// and notices of its result taken by reference.
namespace N;

echo "x\n";
$ref =& strlen("foo");
var_dump($ref);
function t()
{
    \str_replace("a", "b", "c", strlen("d"));
}
t();
echo "ok\n";
