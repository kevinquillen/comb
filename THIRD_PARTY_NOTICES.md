# Third-party notices

PHPCS and PHPCBF are developed by PHPCSStandards and contributors, with earlier
copyright held by Squiz Pty Ltd. The pinned reference is PHPCS 4.0.4 at
`bbdc3d0532623e21838b7041a4364383a8126f96`. Its complete BSD-3-Clause license
is preserved in [PHPCS-LICENSE.txt](compatibility/oracle/PHPCS-LICENSE.txt).
Generated inventory metadata and captured oracle output derive from this source.
No upstream implementation or fixtures have been translated into native code yet.

The isolated oracle uses PHPUnit and related development packages under
BSD-3-Clause or MIT licenses, and Bashunit 0.53.0 under MIT. Dependencies are
downloaded into the ignored `.upstream/` directory rather than redistributed.
The pinned Composer container includes its own PHP and operating system packages.

Rust tooling dependencies and their license expressions are recorded in
[dependency-licenses.json](compatibility/oracle/dependency-licenses.json).
These are development tooling dependencies. Packaging, complete distribution
notices, and an SBOM remain future release work.
