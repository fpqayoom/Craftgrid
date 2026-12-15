package com.fpqayoom.gridcraft;

import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipDescription;
import android.content.ClipboardManager;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.util.Log;
import android.widget.Toast;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;

public final class MainActivity extends NativeActivity {
    private static final String TAG = "GridCraft";
    private static final int REQUEST_OPEN = 4101;
    private static final int REQUEST_SAVE = 4102;
    private String pendingOpenKind;
    private byte[] pendingSave;
    private String pendingSaveName;

    private static native void nativeDocumentPicked(String kind, String name, byte[] contents);

    public void openGridCraftDocument(String kind) {
        runOnUiThread(() -> {
            pendingOpenKind = kind;
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            if ("picture".equals(kind)) {
                intent.setType("image/*");
            } else {
                intent.setType("*/*");
                intent.putExtra(Intent.EXTRA_MIME_TYPES, new String[] {
                    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                    "application/vnd.ms-excel",
                    "application/vnd.ms-excel.sheet.macroEnabled.12",
                    "application/vnd.ms-excel.sheet.binary.macroEnabled.12",
                    "application/vnd.oasis.opendocument.spreadsheet",
                    "text/csv",
                    "text/tab-separated-values",
                    "text/plain",
                    "application/json",
                    "application/x-sylk",
                    "application/octet-stream"
                });
            }
            startActivityForResult(intent, REQUEST_OPEN);
        });
    }

    public void saveGridCraftDocument(String name, byte[] contents) {
        runOnUiThread(() -> {
            pendingSave = contents;
            pendingSaveName = name;
            Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType(mimeType(name));
            intent.putExtra(Intent.EXTRA_TITLE, name);
            startActivityForResult(intent, REQUEST_SAVE);
        });
    }

    public String readGridCraftClipboardText() {
        ClipboardManager clipboard = (ClipboardManager) getSystemService(CLIPBOARD_SERVICE);
        if (clipboard == null) {
            return null;
        }
        ClipData clip = clipboard.getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) {
            return null;
        }
        ClipDescription description = clip.getDescription();
        if (!description.hasMimeType(ClipDescription.MIMETYPE_TEXT_PLAIN)
                && !description.hasMimeType(ClipDescription.MIMETYPE_TEXT_HTML)) {
            return null;
        }
        CharSequence text = clip.getItemAt(0).coerceToText(this);
        return text == null ? null : text.toString();
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (resultCode != RESULT_OK || data == null || data.getData() == null) {
            if (requestCode == REQUEST_SAVE) {
                pendingSave = null;
                pendingSaveName = null;
            }
            if (requestCode == REQUEST_OPEN) {
                pendingOpenKind = null;
                nativeDocumentPicked("", "", new byte[0]);
            }
            return;
        }

        Uri uri = data.getData();
        if (requestCode == REQUEST_OPEN) {
            String kind = pendingOpenKind;
            pendingOpenKind = null;
            try (InputStream input = getContentResolver().openInputStream(uri)) {
                if (input == null) {
                    throw new IOException("The document provider returned no input stream");
                }
                nativeDocumentPicked(kind == null ? "" : kind, displayName(uri), readFully(input));
            } catch (IOException error) {
                Log.e(TAG, "Could not read the selected document", error);
                Toast.makeText(this, "Could not read the selected document", Toast.LENGTH_LONG).show();
                nativeDocumentPicked("", "", new byte[0]);
            }
        } else if (requestCode == REQUEST_SAVE) {
            byte[] contents = pendingSave;
            String name = pendingSaveName;
            pendingSave = null;
            pendingSaveName = null;
            if (contents == null) {
                return;
            }
            try (OutputStream output = getContentResolver().openOutputStream(uri, "wt")) {
                if (output == null) {
                    throw new IOException("The document provider returned no output stream");
                }
                output.write(contents);
            } catch (IOException error) {
                Log.e(TAG, "Could not save " + name, error);
                Toast.makeText(this, "Could not save the selected document", Toast.LENGTH_LONG).show();
            }
        }
    }

    private String displayName(Uri uri) {
        try (Cursor cursor = getContentResolver().query(uri, null, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                int column = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (column >= 0) {
                    String name = cursor.getString(column);
                    if (name != null && !name.isEmpty()) {
                        return name;
                    }
                }
            }
        }
        String path = uri.getLastPathSegment();
        return path == null || path.isEmpty() ? "Workbook.xlsx" : path;
    }

    private byte[] readFully(InputStream input) throws IOException {
        ByteArrayOutputStream output = new ByteArrayOutputStream();
        byte[] buffer = new byte[8192];
        int read;
        while ((read = input.read(buffer)) != -1) {
            output.write(buffer, 0, read);
        }
        return output.toByteArray();
    }

    private String mimeType(String name) {
        String lower = name.toLowerCase(java.util.Locale.ROOT);
        if (lower.endsWith(".pdf")) return "application/pdf";
        if (lower.endsWith(".csv")) return "text/csv";
        if (lower.endsWith(".html")) return "text/html";
        if (lower.endsWith(".json")) return "application/json";
        if (lower.endsWith(".xlsm")) return "application/vnd.ms-excel.sheet.macroEnabled.12";
        if (lower.endsWith(".xlsb")) return "application/vnd.ms-excel.sheet.binary.macroEnabled.12";
        if (lower.endsWith(".xls")) return "application/vnd.ms-excel";
        if (lower.endsWith(".xlsx")) {
            return "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
        }
        if (lower.endsWith(".ods")) return "application/vnd.oasis.opendocument.spreadsheet";
        return "application/octet-stream";
    }
}
