# Synthetic metadata collision

`synthetic-metadata-repeat.arxml` is the newly authored example supplied for the
2026-11-02 laptop investigation. It is not a redacted/reduced production file.
All names, GIDs and CAN identifiers are invented. The original supplied bytes
are preserved. It contains one CAN message with no editable signals and is an
import/indexing fixture, not a transmit demo. XML well-formedness is checked;
no AUTOSAR XSD validation or private-database compatibility is claimed.

Two `SDG-CAPTION` definitions under distinct unnamed SDGs share a reference path.
`tests/test_import_diagnostics.py` exercises both Cansim and pinned cantools:
the repeated case rejects; changing only the second caption name imports;
conflicting CAN definitions also reject. The original input is never rewritten.

The [AUTOSAR R24-11 Generic Structure Template](https://www.autosar.org/fileadmin/standards/R24-11/FO/AUTOSAR_FO_TPS_GenericStructureTemplate.pdf)
§4.3.1 (`TPS_GST_00018`, `TPS_GST_00019`, `constr_2508`) defines name scope by the
nearest Identifiable ancestor and requires unique short names within it. Tables
4.19–4.21 describe SDG GID as a generic identifier and SdgCaption as Referrable;
captions can be reference targets. For this synthetic arrangement, our reading
is that different GIDs do not establish distinct caption namespaces.

Decision: repeated named paths, including identical captions, remain outside the
tracer's supported resolved-extract boundary. Do not strip ADMIN-DATA, choose
first/last definitions or disable strict parsing. The namespace URI alone does
not establish the private file's release, validity or intended variation/merge
semantics. Local validation/export must use its applicable schema and source
tool; this regression is not an automatic export repair.
