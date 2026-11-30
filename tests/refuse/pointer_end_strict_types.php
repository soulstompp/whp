<?php declare(strict_types=1); function f() { return [1, 2]; } echo "a\n"; var_dump(end(f())); echo "b\n"; // refused here
