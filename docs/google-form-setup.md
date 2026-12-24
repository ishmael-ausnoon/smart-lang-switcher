# วิธีสร้าง Google Form สำหรับรับแจ้งคำผิด (`Smart Lang Switcher`)

ใช้ **Google Apps Script** สร้าง Google Form (พร้อม **Dropdown** เลือกทิศทางภาษาและโหมด) + Google Sheet เก็บคำตอบ + ลิงก์ `google_form_url` พร้อม placeholder `{typed}`, `{output}`, `{direction}`, `{mode}`, `{app}`, `{version}` อัตโนมัติในครั้งเดียว

## ขั้นตอนใช้งาน
1. เปิด <https://script.google.com> แล้วกด **โครงการใหม่ (New project)** (หรือเปิดโปรเจกต์เดิม)
2. ลบโค้ดเดิมออก แล้วคัดลอกโค้ดด้านล่างไปวาง
3. กด **บันทึก** แล้วกด **เรียกใช้ (Run)** *(กดอนุญาตสิทธิ์บัญชี Google ของตัวเอง)*
4. ดูผลลัพธ์ในช่อง **Execution log** ด้านล่าง แล้วคัดลอกบรรทัด `google_form_url = "https://..."`
5. นำไปวางใน `%APPDATA%\SmartLangSwitcher\config.toml` แล้วคลิกขวาที่ System Tray → **Reload Config** (หรือส่งลิงก์ให้ผู้พัฒนาอัปเดตค่าเริ่มต้นในโปรแกรม)

## โค้ด Google Apps Script (แบบ Dropdown)

```javascript
function createSmartLangSwitcherFeedbackForm() {
  const form = FormApp.create('Smart Lang Switcher — รายงานคำที่สลับผิด');
  form.setDescription(
    'แจ้งคำที่ Smart Lang Switcher สลับภาษาผิด หรือตัดคำหลอน\n' +
    '⚠️ กรุณาอย่าส่งรหัสผ่าน ข้อมูลผู้ป่วย เลขบัตรประชาชน หรือข้อความลับส่วนบุคคล'
  );

  const typed = form.addTextItem()
    .setTitle('คำที่พิมพ์ตั้งต้น (คีย์จริงที่กด)')
    .setRequired(true);

  const output = form.addTextItem()
    .setTitle('ผลลัพธ์ที่ระบบสลับผิด')
    .setRequired(true);

  form.addTextItem()
    .setTitle('ผลลัพธ์ที่ควรจะเป็น (ไม่บังคับ)')
    .setRequired(false);

  const direction = form.addListItem()
    .setTitle('ทิศทางภาษาตอนเริ่มพิมพ์')
    .setChoiceValues(['TH -> EN', 'EN -> TH'])
    .setRequired(true);

  const mode = form.addListItem()
    .setTitle('โหมดที่ใช้งาน')
    .setChoiceValues(['zero_switch', 'en_default', 'th_default', 'manual'])
    .setRequired(false);

  const app = form.addTextItem()
    .setTitle('โปรแกรมที่ใช้งาน (.exe)')
    .setRequired(false);

  const version = form.addTextItem()
    .setTitle('เวอร์ชัน Smart Lang Switcher')
    .setRequired(false);

  form.addParagraphTextItem()
    .setTitle('รายละเอียดเพิ่มเติม (ไม่บังคับ)')
    .setRequired(false);

  const sheet = SpreadsheetApp.create('Smart Lang Switcher — Feedback Responses');
  form.setDestination(FormApp.DestinationType.SPREADSHEET, sheet.getId());

  // หมายเหตุ: ListItem (Dropdown) ต้องใส่ค่าที่ตรงกับตัวเลือกตอนสร้าง toPrefilledUrl()
  // แล้วจึงแทนค่าเป็น {direction} และ {mode} ภายหลัง
  const prefill = form.createResponse()
    .withItemResponse(typed.createResponse('__TYPED__'))
    .withItemResponse(output.createResponse('__OUTPUT__'))
    .withItemResponse(direction.createResponse('TH -> EN'))
    .withItemResponse(mode.createResponse('zero_switch'))
    .withItemResponse(app.createResponse('__APP__'))
    .withItemResponse(version.createResponse('__VERSION__'))
    .toPrefilledUrl()
    .replace('__TYPED__', '{typed}')
    .replace('__OUTPUT__', '{output}')
    .replace(/TH(?:\+|%20)-(?:>|%3E)(?:\+|%20)EN/, '{direction}')
    .replace('zero_switch', '{mode}')
    .replace('__APP__', '{app}')
    .replace('__VERSION__', '{version}');

  Logger.log('=== เปิดจัดการฟอร์ม ===\n' + form.getEditUrl());
  Logger.log('=== Google Sheet เก็บคำตอบ ===\n' + sheet.getUrl());
  Logger.log('=== คัดลอกบรรทัดนี้ไปวางใน config.toml ===\ngoogle_form_url = "' + prefill + '"');
}
```

## คำแนะนำป้องกันการส่งคำมั่ว / สแปม
- ในหน้าแก้ไข Google Form → **การตั้งค่า (Settings)** → เปิด **จำกัดการตอบกลับ 1 ครั้ง** (ต้องล็อกอินบัญชี Google)
- หรือเปิดรับแจ้งเตือนเมื่อมีคำตอบใหม่ผ่าน Google Sheet → **เครื่องมือ (Tools) → กฎการแจ้งเตือน (Notification rules)**
- หมายเหตุ: ตัว `sls.exe` จะเปิดลิงก์ใน Browser เฉพาะเมื่อผู้ใช้กดเมนูเองเท่านั้น (ยังคงเป็น **Zero Network** 100%)
