<?php
echo "a\n";
try {
    goto out; // refused here
} finally {
    echo "f\n";
}
out:
echo "b\n";
