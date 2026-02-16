package jv;

public class Main {
    // handled error in Java with exeptions and try/catch block
    // doesn't stop the whole program
    public static int divSafe(int a, int b) {
        try {
            return a / b;
        } catch (Exception e) {
            System.out.println("cannot divide by 0");
            return 0;
        }
    }

    // handled but stops the program as the developer wants
    public static int divThrows(int a, int b) {
        try {
            return a / b;
        } catch (Exception e) {
            throw new IllegalArgumentException("cannot divide by 0");
        }
    }

    // unsafe and has unexpected behaviour
    public static int divDanger(int a, int b) {
        return a / b;
    }

    public static void main(String[] args) {
        while (true) {
            int a = divSafe(3, 0);
            // int a = divThrows(3, 0);
            // int a = divDanger(3, 0);

            System.out.println(a);
            try {
                Thread.sleep(1000);
            } catch (InterruptedException e) {
                e.printStackTrace();
            }
        }
    }
}