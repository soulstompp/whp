<?php
echo "before\n";
if (true) {
    enum E
    {
        case A;
        public $x; // refused here
    }
}
echo "after\n";
