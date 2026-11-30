<?php
echo "before\n";
trait T {
    const K = 1;
}
class C {
    use T;
    const K = 2;
}
