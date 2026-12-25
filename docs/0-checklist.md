## Dev Checklist: สร้าง Key-Value Database ด้วย Rust

### 1. ตั้งค่าโปรเจกต์
- [x] ติดตั้ง Rust ผ่าน `rustup`
- [x] สร้างโปรเจกต์: `cargo new rust-db`
- [x] ตั้งค่า Git และเพิ่ม `.gitignore`
- [x] แยกโฟลเดอร์ `src/`, `tests/`, `data/`
- [x] เพิ่ม dependencies ที่จำเป็น: `anyhow`, `thiserror`, `serde`, `serde_json`
- [x] ตั้งค่า formatter และ linter: `cargo fmt`, `cargo clippy`

### 2. ออกแบบ API ขั้นต้น
- [x] กำหนดชนิดข้อมูล `Database`
- [x] ใช้ `HashMap<String, String>` เป็น storage ใน memory
- [x] สร้างเมธอด `new()`
- [x] สร้างเมธอด `set(key, value)`
- [x] สร้างเมธอด `get(key)`
- [x] สร้างเมธอด `delete(key)`
- [x] สร้างเมธอด `exists(key)`
- [x] สร้างเมธอด `len()`
- [x] ระบุพฤติกรรมเมื่อไม่พบ key ให้ชัดเจน

### 3. เขียน Unit Tests
- [x] ทดสอบสร้าง database เปล่า
- [x] ทดสอบ `SET` แล้ว `GET` ได้ค่าถูกต้อง
- [x] ทดสอบเขียนทับ key เดิม
- [x] ทดสอบลบ key
- [x] ทดสอบอ่าน key ที่ไม่มี
- [x] ทดสอบ key หรือ value เป็นข้อความว่าง
- [x] รัน `cargo test` ให้ผ่านทั้งหมด

### 4. สร้าง Command Model
- [x] สร้าง enum `Command`
- [x] รองรับ `Set { key, value }`
- [x] รองรับ `Delete { key }`
- [x] กำหนดรูปแบบข้อมูลที่จะบันทึกลงไฟล์
- [x] ทำให้ `Command` รองรับ `Serialize` และ `Deserialize`
- [x] ทดสอบ serialize และ deserialize

ตัวอย่างโครงสร้าง:

```rust
#[derive(Debug, Serialize, Deserialize)]
enum Command {
    Set { key: String, value: String },
    Delete { key: String },
}
```

### 5. ทำ Persistent Storage แบบ Append-Only Log
- [ ] กำหนดตำแหน่งไฟล์ เช่น `data/database.log`
- [ ] สร้างไฟล์โดยอัตโนมัติหากยังไม่มี
- [ ] ทุก `SET` ต้องเขียนคำสั่งต่อท้ายไฟล์
- [ ] ทุก `DELETE` ต้องเขียนคำสั่งต่อท้ายไฟล์
- [ ] flush ข้อมูลลงดิสก์ตามความเหมาะสม
- [ ] รองรับการเปิด database จากไฟล์เดิม
- [ ] อ่าน log ทีละ record และสร้าง state กลับเข้า `HashMap`
- [ ] ข้ามหรือรายงาน error ของ record ที่เสียหายอย่างเหมาะสม

### 6. ทดสอบความคงอยู่ของข้อมูล
- [ ] เขียนข้อมูลลง database
- [ ] ปิด database หรือจบโปรแกรม
- [ ] เปิดใหม่ด้วยไฟล์เดิม
- [ ] ตรวจสอบว่าอ่านข้อมูลเดิมได้
- [ ] ตรวจสอบว่า key ที่ถูกลบยังไม่กลับมา
- [ ] ทดสอบเขียนทับ key หลายครั้ง
- [ ] ทดสอบไฟล์ database ว่าง
- [ ] ทดสอบไฟล์ database เสียหรือ JSON ไม่ถูกต้อง

### 7. สร้าง CLI แบบ Interactive
- [ ] เพิ่ม `rustyline` หรือใช้ `std::io`
- [ ] แสดง prompt เช่น `rust-db> `
- [ ] รองรับ `SET key value`
- [ ] รองรับ `GET key`
- [ ] รองรับ `DELETE key`
- [ ] รองรับ `EXISTS key`
- [ ] รองรับ `KEYS`
- [ ] รองรับ `EXIT` หรือ `QUIT`
- [ ] แสดงข้อความ error ที่ผู้ใช้เข้าใจได้
- [ ] รองรับ value ที่มีช่องว่าง หรือกำหนดข้อจำกัดให้ชัดเจน

ตัวอย่างการใช้งาน:

```text
rust-db> SET username alice
OK
rust-db> GET username
alice
rust-db> DELETE username
OK
rust-db> GET username
(nil)
```

### 8. จัดการ Error ให้ชัดเจน
- [ ] แยก error ของ storage, parse และ command
- [ ] ใช้ `thiserror` สร้าง error type ของระบบ
- [ ] ไม่ใช้ `unwrap()` หรือ `expect()` ใน production path
- [ ] แจ้ง path ของไฟล์เมื่อเกิด file error
- [ ] แจ้งคำสั่งที่ไม่ถูกต้องโดยไม่ทำให้โปรแกรมหยุด
- [ ] กำหนดพฤติกรรมเมื่อ disk เต็มหรือเขียนไฟล์ไม่ได้

### 9. ทำ Log Compaction
- [ ] ตรวจสอบขนาด log file
- [ ] สร้างไฟล์ temporary สำหรับ compact
- [ ] เขียนเฉพาะค่า state ล่าสุดลงไฟล์ใหม่
- [ ] flush และ sync ไฟล์ใหม่ก่อนแทนที่ไฟล์เดิม
- [ ] เปลี่ยนชื่อไฟล์แบบ atomic เมื่อระบบรองรับ
- [ ] เปิด log ใหม่หลัง compact สำเร็จ
- [ ] ลบ temporary file เมื่อเกิดข้อผิดพลาด
- [ ] ทดสอบว่า compact แล้วข้อมูลไม่สูญหาย
- [ ] ทดสอบหยุดโปรแกรมระหว่าง compact หากต้องการเพิ่มความทนทาน

### 10. เพิ่มประสิทธิภาพด้วย Index
- [ ] เปลี่ยน index จาก `key → value` เป็น `key → file offset`
- [ ] เก็บ offset และขนาด record
- [ ] ใช้ `Seek` เพื่ออ่านเฉพาะ value ที่ต้องการ
- [ ] ตรวจสอบว่าการเขียนทับ key อัปเดต offset ถูกต้อง
- [ ] ตรวจสอบว่า `DELETE` เอา key ออกจาก index
- [ ] วัด memory usage ก่อนและหลังใช้ offset index
- [ ] วัดเวลา `GET` สำหรับข้อมูลขนาดใหญ่

### 11. Data Integrity
- [ ] เพิ่มความยาวของ record ก่อน payload
- [ ] เพิ่ม checksum เช่น CRC32 ต่อ record
- [ ] ตรวจ checksum ก่อนอ่าน record
- [ ] จัดการ log ที่เขียนไม่ครบจากการปิดโปรแกรมกะทันหัน
- [ ] ใช้ temporary file สำหรับงานที่ต้องแทนที่ไฟล์
- [ ] พิจารณาใช้ `sync_all()` เมื่อเน้น durability
- [ ] เขียนเอกสารว่าระบบรับประกันความคงทนของข้อมูลระดับใด

### 12. Concurrency
- [ ] ระบุว่า database รองรับหลาย thread หรือไม่
- [ ] เริ่มต้นด้วย `RwLock<HashMap<...>>` หากต้องการ concurrent reads
- [ ] ป้องกันการเขียน log พร้อมกัน
- [ ] ทดสอบหลาย thread อ่านและเขียนพร้อมกัน
- [ ] ระวัง deadlock และ lock scope ที่ยาวเกินไป
- [ ] กำหนดพฤติกรรมเมื่อมีหลาย process เปิดไฟล์ database เดียวกัน

### 13. TCP Server
- [ ] เพิ่ม `tokio`
- [ ] เปิด `TcpListener`
- [ ] กำหนด protocol แบบข้อความหรือ binary
- [ ] รองรับ `SET`, `GET`, `DELETE` ผ่าน network
- [ ] แยก command parser ออกจาก network layer
- [ ] จำกัดขนาด request เพื่อป้องกัน memory abuse
- [ ] จัดการ client disconnect
- [ ] เพิ่ม timeout สำหรับ connection
- [ ] ทดสอบด้วย `nc` หรือเขียน client test

### 14. Documentation
- [ ] เขียน `README.md`
- [ ] อธิบายวิธี build: `cargo build`
- [ ] อธิบายวิธีรัน: `cargo run`
- [ ] อธิบายรูปแบบคำสั่ง CLI
- [ ] อธิบายตำแหน่งไฟล์ข้อมูล
- [ ] อธิบายข้อจำกัดปัจจุบัน
- [ ] เพิ่มตัวอย่างการใช้งาน
- [ ] อธิบาย architecture คร่าว ๆ
- [ ] ระบุสิ่งที่ยังไม่รองรับ เช่น transaction, SQL, replication

### 15. Quality Gate ก่อนจบแต่ละ Milestone
- [ ] `cargo fmt --check` ผ่าน
- [ ] `cargo clippy -- -D warnings` ผ่าน
- [ ] `cargo test` ผ่าน
- [ ] ไม่มี `unwrap()` ใน logic หลัก
- [ ] ทดสอบเปิดใหม่หลังเขียนข้อมูลแล้ว
- [ ] ทดสอบกรณีไฟล์เสียหาย
- [ ] อัปเดต README และ changelog
- [ ] commit งานเป็นส่วนเล็ก ๆ ที่ย้อนกลับได้

## Milestone ที่แนะนำ

| Milestone | ผลลัพธ์ |
|---|---|
| M1 | In-memory `HashMap` พร้อม `SET`, `GET`, `DELETE` |
| M2 | CLI interactive ใช้งานจาก terminal ได้ |
| M3 | ข้อมูลอยู่รอดหลังปิดและเปิดโปรแกรมใหม่ |
| M4 | Append-only log พร้อม recovery |
| M5 | Compaction ลดขนาดไฟล์ได้ |
| M6 | Offset index เพื่อลดการใช้ memory |
| M7 | TCP server รองรับ client ภายนอก |
| M8 | Concurrency, checksum และ durability ที่ดีขึ้น |

**เป้าหมายแรกที่ควรทำ:** ไปให้ถึง M3 ก่อน—มี CLI, ทำ `SET/GET/DELETE` ได้ และข้อมูลยังอยู่หลังเปิดโปรแกรมใหม่.
