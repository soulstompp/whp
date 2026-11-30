<?php

namespace Foo\Bar {
    final
    class
    _ {}
}

namespace Baz {
    interface _ {}
    enum _e {}
}

namespace Qux {
    trait _ {}
}

namespace {
    echo "start\n";
    if (false) {
        abstract class _ {}
    }
    enum _ {}
    class __ {}
    $e = error_get_last(); unset($e['file']); var_dump($e);
}
