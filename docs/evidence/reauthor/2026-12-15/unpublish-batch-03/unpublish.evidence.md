# Unpublish superseded legacy outputs (#2414)

Every write through scripts/programme-record.py: documents.publish {id, publish: false} with If-Match on the live version; the read-back prints the document row.
