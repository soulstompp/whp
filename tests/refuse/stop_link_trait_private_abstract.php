<?php
echo "before\n";
trait T {
    abstract private function m();
    abstract private function n();
}
abstract class C {
    use T;
}
echo "after\n";
