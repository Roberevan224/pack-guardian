package org.packguardian.android;

import android.app.Activity;
import android.os.Bundle;
import android.content.SharedPreferences;\nimport android.content.Intent;\nimport android.net.Uri;
import android.graphics.Typeface;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Set;\nimport java.net.HttpURLConnection;\nimport java.net.URL;\nimport org.json.JSONObject;

public class MainActivity extends Activity {
    private SharedPreferences prefs;
    private final ArrayList<String> blocked = new ArrayList<>();
    private final ArrayList<String> allowed = new ArrayList<>();
    private LinearLayout blockedList;
    private LinearLayout allowedList;
    private CheckBox enabled;\n    private TextView updateStatus;

    @Override
    public void onCreate(Bundle state) {
        super.onCreate(state);
        prefs = getSharedPreferences("pack_guardian_policy", MODE_PRIVATE);
        blocked.addAll(prefs.getStringSet("blocked", new HashSet<String>()));
        allowed.addAll(prefs.getStringSet("allowed", new HashSet<String>()));

        ScrollView scroll = new ScrollView(this);
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setPadding(dp(20), dp(20), dp(20), dp(24));
        scroll.addView(root);

        TextView title = new TextView(this);
        title.setText("🐺 Pack Guardian");
        title.setTextSize(26);
        title.setTypeface(Typeface.DEFAULT, Typeface.BOLD);
        root.addView(title);

        TextView subtitle = new TextView(this);
        subtitle.setText("Android preview · local policy editor");
        subtitle.setTextSize(14);
        root.addView(subtitle);

        TextView notice = new TextView(this);
        notice.setText("Preview only: this app saves policy settings on this device. It does not yet block websites, control other apps, or connect to an organization server.");
        notice.setPadding(0, dp(14), 0, dp(14));
        root.addView(notice);

        enabled = new CheckBox(this);
        enabled.setText("Enable policy (saved setting only)");
        enabled.setChecked(prefs.getBoolean("enabled", false));
        root.addView(enabled);

        EditText domain = new EditText(this);
        domain.setSingleLine(true);
        domain.setHint("example.com");
        root.addView(domain);

        LinearLayout actions = new LinearLayout(this);
        Button addBlocked = new Button(this);
        addBlocked.setText("Add blocked");
        Button addAllowed = new Button(this);
        addAllowed.setText("Add allowed");
        actions.addView(addBlocked, new LinearLayout.LayoutParams(0, -2, 1));
        actions.addView(addAllowed, new LinearLayout.LayoutParams(0, -2, 1));
        root.addView(actions);

        addSection(root, "Blocked domains");
        blockedList = new LinearLayout(this);
        blockedList.setOrientation(LinearLayout.VERTICAL);
        root.addView(blockedList);

        addSection(root, "Allowed domains");
        allowedList = new LinearLayout(this);
        allowedList.setOrientation(LinearLayout.VERTICAL);
        root.addView(allowedList);

        Button save = new Button(this);
        save.setText("Save policy");
        root.addView(save);

        addBlocked.setOnClickListener(v -> addDomain(domain, blocked));
        addAllowed.setOnClickListener(v -> addDomain(domain, allowed));
        save.setOnClickListener(v -> savePolicy());

        renderDomains();
        setContentView(scroll);
    }

    private void addSection(LinearLayout root, String label) {
        TextView heading = new TextView(this);
        heading.setText(label);
        heading.setTextSize(18);
        heading.setTypeface(Typeface.DEFAULT, Typeface.BOLD);
        heading.setPadding(0, dp(18), 0, dp(6));
        root.addView(heading);
    }

    private void addDomain(EditText input, ArrayList<String> destination) {
        String value = input.getText().toString().trim().toLowerCase();
        if (!value.matches("(?=.{1,253}$)([a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)(\\.[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?)+")) {
            Toast.makeText(this, "Enter a domain such as example.com", Toast.LENGTH_SHORT).show();
            return;
        }
        if (!destination.contains(value)) destination.add(value);
        input.setText("");
        renderDomains();
    }

    private void renderDomains() {
        renderList(blockedList, blocked);
        renderList(allowedList, allowed);
    }

    private void renderList(LinearLayout container, ArrayList<String> values) {
        container.removeAllViews();
        for (String value : new ArrayList<>(values)) {
            LinearLayout row = new LinearLayout(this);
            row.setOrientation(LinearLayout.HORIZONTAL);
            TextView text = new TextView(this);
            text.setText(value);
            text.setTextSize(15);
            row.addView(text, new LinearLayout.LayoutParams(0, -2, 1));
            Button remove = new Button(this);
            remove.setText("Remove");
            remove.setOnClickListener(v -> {
                values.remove(value);
                renderDomains();
            });
            row.addView(remove);
            container.addView(row);
        }
        if (values.isEmpty()) {
            TextView empty = new TextView(this);
            empty.setText("No domains added");
            container.addView(empty);
        }
    }

    private void checkForUpdates() {
        updateStatus.setText("Checking GitHub Releases...");
        new Thread(() -> {
            HttpURLConnection connection = null;
            try {
                URL url = new URL("https://api.github.com/repos/Roberevan224/pack-guardian/releases/latest");
                connection = (HttpURLConnection) url.openConnection();
                connection.setRequestMethod("GET");
                connection.setConnectTimeout(10000);
                connection.setReadTimeout(10000);
                connection.setRequestProperty("Accept", "application/vnd.github+json");
                int code = connection.getResponseCode();
                if (code == 404) {
                    runOnUiThread(() -> updateStatus.setText("No published release is available yet."));
                    return;
                }
                if (code != 200) throw new Exception("GitHub returned HTTP " + code);
                java.io.ByteArrayOutputStream output = new java.io.ByteArrayOutputStream();
                java.io.InputStream input = connection.getInputStream();
                byte[] buffer = new byte[4096];
                int count;
                while ((count = input.read(buffer)) != -1) output.write(buffer, 0, count);
                input.close();
                JSONObject release = new JSONObject(output.toString("UTF-8"));
                String tag = release.optString("tag_name", "latest");
                String page = release.optString("html_url", "https://github.com/Roberevan224/pack-guardian/releases");
                runOnUiThread(() -> {
                    updateStatus.setText("Latest published release: " + tag + ". Open the release page to review and install it.");
                    Button open = new Button(this);
                    open.setText("Open release page");
                    open.setOnClickListener(v -> startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(page))));
                    ((ViewGroup) updateStatus.getParent()).addView(open);
                });
            } catch (Exception error) {
                runOnUiThread(() -> updateStatus.setText("Update check failed: " + error.getMessage()));
            } finally {
                if (connection != null) connection.disconnect();
            }
        }).start();
    }

    private void savePolicy() {
        prefs.edit()
            .putBoolean("enabled", enabled.isChecked())
            .putStringSet("blocked", new HashSet<>(blocked))
            .putStringSet("allowed", new HashSet<>(allowed))
            .apply();
        Toast.makeText(this, "Policy saved on this device", Toast.LENGTH_SHORT).show();
    }

    private int dp(int value) {
        return (int) (value * getResources().getDisplayMetrics().density + 0.5f);
    }
}
