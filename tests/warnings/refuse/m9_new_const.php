<?php
final class Foo {
    const A = 1;
    const B = [
        'foo' => DOES_NOT_EXIST, // refused here
    ];
}
echo Foo::A, "\n";
new Foo();
