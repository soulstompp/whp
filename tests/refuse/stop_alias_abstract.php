<?php
echo "before\n";
trait T { function m() {} }
class C {
    use T {
        m as abstract;
    }
}
